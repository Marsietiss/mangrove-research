# STEP1-REFUTE-B-1: attribution, cost, ownership and the build order

Independent refuter, lens (b): ATTRIBUTION, COST, OWNERSHIP AND THE BUILD ORDER. Not the author.
Documents only: no code, no cargo, no game, no network writes, no subagents, no worktree edits.
Baseline read-only: build-l5-pb14 at 8c2ad1e. Read in full or in the cited sections:
STEP1-COUNT-BY-BLOCK-DESIGN-1.md (all), ZEROCOPY-MASTER-PLAN-1.md (all), the port map
(ref/mangrove-combine-port-map-20261203.md, treated as DATA), build-zc-public/docs/port-map-response.md,
build-zc-public/docs/findings-exchange.md, DESC-TABLE-HOOK-REVISION-1.md (sections 0, 1, 5, 6),
ALLOC-VERSION-WAIT-DESIGN-1.md (sections 5.6, 6, 11, 14), LATE-UPLOAD-RACE-DESIGN-1.md (sections 3,
4.1, 5, 6, 7, 10, 12), RING-ROUTE-DESIGN-1.md (sections 6, 12), CONDUCTOR.md, CLAUDE.md, PROJECT.md,
the WORKBOARD tail and the lines on the port map and the eight-step plan.

Labels: CODE (read in the baseline or the named tree), MEASURED (a recorded run), THEIRS (relayed,
not re-derived here), GUESS (estimate). Limitations: H_Lim / I_Lim / U_Lim. PB-13 stays the only
H_Lim. Nothing below declares anything impossible. No em dashes. No kit text, no handles, no local
paths.

## VERDICT: BUILD WITH CHANGES

The count-first direction is right and step 1 must be the first build. It is not buildable as
specified. Two P0s sit inside the count stage itself: one joined arm (LATE_UPLOAD_COUNT) is not
byte-identical because its re-ask calls GetWriteWatch with the reset flag, and the joined arms are
laid on together so each contaminates the numbers the others exist to produce. Two P0s sit in the
ownership table and the build order: the placement row gives the single implementation to an
unbuilt, HELD design while the only working implementation is declared a duplicate, and build-order
item 4 is gated on two deliverables that no stage builds. All four are text-fixable. The behaviour
stages (heap hooks, substitution, steps 5 to 8) stay held exactly as the accepted port verdict says.

What I could not break is listed at the end. The largest thing I could not break is the count-first
order itself and the 2.5 double-count resolution; the largest thing I did break is the claim that
the count stage changes no byte.

---

## P0 FINDINGS

### P0-1 The joined LATE count arm is not byte-identical: its re-ask resets the write watch

CLAIM UNDER TEST (ALLOC sec 6, consumed by STEP1 build-order item 2 and by LATE sec 6): "No
counter requires a behaviour change to produce its number ... `watch::writes` watch.rs:1918 reads
the journal/kernel, it does not reset bits at ask time." LATE sec 6: "`late_cpu`: ... re-ask the
write watch over the piece at land time (`watch::writes` with the standing asking)."

CODE (build-l5-pb14): `kernel_written_in` (watch.rs:718) calls `GetWriteWatch` with
`WRITE_WATCH_FLAG_RESET = 1` (watch.rs:720, 734). `writes` (watch.rs:1918) is
`writes_with(..., standing = true)`; in `writes_with` (watch.rs:1925), a range is answered from
the journal only while `answer_ahead` covers it or it is ours or it was published (watch.rs:1930,
1936, 1941). A landed piece outside that coverage falls through to `Asking::hold` and then
`kernel_written` (watch.rs:1964 to 1978): a real kernel call that RESETS the write-tracking state
and then journals what it saw (`note_found`, watch.rs:369). The design's parenthetical is false as
written: the counter's "read" is a state-changing call on the uncovered path.

Concrete sequence: a piece is landed at time T; the title stored to the same page at T+1 (the very
window the late-upload race is about); the count arm's re-ask at T+2 finds the page, journals it
under a new asking, and resets the bit; the next refresh's kernel ask at T+3 finds nothing and the
journal for that range now answers with the T+2 set, which lacks nothing it saw but whose bit was
consumed for any write concurrent with the T+2 call. A title write that races the count's own
GetWriteWatch can be cleared without being seen by the refresh, so the refresh can copy fewer bytes
than the old path would have. The rate is U_Lim (the same GetWriteWatch concurrent-write race the
old path accepts once per epoch, now accepted once per landed piece), but the count arm is no longer
a pure observer, and the hazard it adds is the exact hazard it was built to measure.

Cost is the same defect seen from the other side. Each uncovered re-ask is a kernel call (the code
comment at watch.rs:869 puts a resetting call at 30 to 70 microseconds whatever the range). LATE
sec 6 says "per-piece re-ask adds" with no bound. At a thousand landed pieces a frame the arm adds
30 to 70 ms of kernel calls, which alone would destroy a measured run.

Smallest fix: add a `writes_peek(first, last) -> Peek` that (a) answers from the journal or the
epoch map when covered, (b) otherwise returns `Uncovered` and counts it, and (c) NEVER calls
GetWriteWatch. The LATE counter uses the peek; the uncovered bytes are reported as a third tally
("not observable without asking"), not guessed. Must-fail test
`late_upload_count_does_not_change_the_next_refresh`: over a synthetic sequence (title write to a
piece after submit, before land, with a second refresh after), the refresh's copied byte set and
output bytes are identical with the count arm on and off; the current design FAILS it by
construction because the on arm adds a resetting ask. Counterpart: the peek still counts a write the
journal saw before the land (the positive control).

This is the single change that must be in the text before any count exe is built. It also removes
the unbounded cost.

### P0-2 One ON arm for all count stages contaminates the numbers each stage exists to produce

The design (4.1 item 2, 4.3) says the other count stages "can join step 1's exe in ONE batch ... so
one launch answers many questions". The joined set includes LATE_UPLOAD_COUNT (a re-ask per landed
piece), ALLOC C0 (a read-only gen registry plus per-wait record reads) and settle/back-split timers
on the settle and landing paths.

Concrete sequence: LATE_UPLOAD_COUNT is on and re-asks uncovered ranges. Each such ask journals the
range. A later ask of the same range then answers from `answer_ahead` (watch.rs:930) and never
reaches the kernel walk. The 2.1 counters are hooked at the kernel walk and the coalescing entry
(`kernel_written`, `ask_once`, `ask_ahead`, `ask_rest`), so an ask that the LATE arm has just made
journal-covered is no longer counted or timed by the ask census. The ask population and the
once-per-buffer / once-per-reservation split, which are the inputs to the S2 MS BAR (pool share
greater than 1.5 ms), now depend on whether the LATE arm ran first. The bar can be met or missed by
instrument overlap rather than by title behaviour. That is a false-positive risk on the single
go/no-go that licenses S2.

Second sequence, cost: the ON arm's overhead is the sum of every joined arm, and the design budgets
only the block count (2.8, plus or minus 0.5 ms). Our own measured count instrument is the
precedent: the CPU-only count run printed frames of 47.5 and 47.3 ms against 43 to 44.1 ms in the
neighbouring launches and the note calls its own compare plus snapshot "~4.6-6.7 ms/frame per site"
(CPUONLY-COUNT-RUN-1.md:4-6). A joined arm of that shape does not leave a frame that can be read as
a baseline, and the design itself says the count's frame ms is not a baseline. With five arms the
sum can cross the 0.8 to 1.2 ms noise floor several times over, so the paired ON/OFF overhead A/B
in 2.8 measures the union, not the block count.

Smallest fix: a phase table in section 2 and 4.3, one arm per phase, with (i) the block count alone
first, (ii) the ask census with the LATE arm OFF, (iii) the LATE arm with the ask census OFF,
(iv) the canary arm alone (see P2-1), (v) ALLOC C0 alone if its registry is judged not inert on the
ask path. Each phase prints its own self-cost. The 2.8 budget becomes per-arm plus a stated sum;
nothing is claimed about a joined ON frame. The one-exe rule is kept; the one-A/B rule becomes one
A/B per phase, which is what the user's rule already allows for phases inside one launch.

### P0-3 The ownership table inverts the placement row (and omits the home that already exists)

Section 3.13 gives nine mechanisms and names OURS as the single owner of every one. For eight rows
that is defensible because our implementation is built, banked or verified. For placement it is
not: the port map's own HAS/HAS-NOT table (and the board line that reads it) says the host pool is
implemented and measured on the contributor's side (barpool, VICTORY_HOST_POOLS, 35 to 25 ms) and
is "our OP-9, an implementation task behind a switch" on ours. The table then lists HIS barpool as
the DUPLICATE to consolidate away, while the accepted verdict (port-map-response: proceed with
planning and count-only, HOLD the live placement) holds the only route that would produce ours.

Concrete sequence: the table is adopted; the contributor stops maintaining the host pool because it
is a duplicate; item 4 stays closed because its gate (P0-4) cannot be met; our OP-9 is not built
because live placement is held; the 185 MB direct read, the one mechanism with a measured 10 ms
class prize, ships on neither branch. That is the inversion the brief asks about, and it is real.

Two supporting defects in the same table:

(a) The lowprivate substrate is not in the table at all, although the port map names it as the
second home for the SAME reservation: "His `lowprivate` substrate and our host pool are two homes
for the SAME reservation (its header names one of 185 MB). They must be mutually exclusive, or the
pool checks must come first." Our lowprivate is implemented (board line 2917: lowprivate, L0 DMA,
ASK_FLUSH are ours); it is the incumbent for that reservation. A table whose stated purpose is one
implementation per mechanism cannot omit the mechanism that already owns the block.

(b) The table has no STATUS or INCUMBENT column, so "owner" is read as "delete the other one now".
Ownership should move only when the owner's implementation is measured on the combined baseline, not
when the design names it.

Smallest fix: add three columns, INCUMBENT (working, measured, branch and run), TARGET OWNER, and
STATUS (working / unbuilt / held). For placement: incumbent = the contributor's host pool (THEIRS,
35 to 25 ms, beach), target owner = ours OP-9, status = HELD per the port verdict, with the release
condition written out (the port map incorporates the OP-9 revision 2 protections P0-1 to P0-4 and
P1-1/P1-2 of port-map-response). Add the lowprivate row: owner OURS, incumbent working, conflict
with the host pool for the same reservation, resolution = mutual exclusion with the pool check
first, and the count stage must count ONE of them per reservation (never both). Add the rule in
words: no branch removes a working implementation until the owner's implementation is measured on
the combined baseline.

### P0-4 Build-order item 4 is gated on deliverables that no stage builds

Item 4 (STEP 2 substitution) is gated on "S1 counts safe + the preventing mechanism + the epoch
witness + the ROAD ladder + the pieces 3/4 bus probe + the MS BAR". The design's own stage list
builds: the block count (item 1), the other count stages (item 2), the heap hooks (item 3). S1
(RING-ROUTE sec 6) includes the epoch counters (live-route reader-recording point, write-before-fence
counter) count-only, the ROAD ladder RUN, and the RelevantDone identification procedure, but S1
explicitly does not build the preventing mechanism and explicitly does not decide pieces 3/4 (RING-
ROUTE sec 12: "S1 STILL CANNOT measure the pieces 3/4 GPU bus cost ... that needs the GPU-side probe,
named and run as a separate diagnostic arm"). So item 4 waits on two deliverables that appear
nowhere in 4.1, and item 2's description of S1 ("RING_SUB_COUNT + RING_BOOK + POOL_COUNT") omits the
ladder run and the RelevantDone procedure that S1 also requires.

Concrete sequence: items 1 to 3 are built and reviewed; item 4 is reached; the preventing mechanism
has no design owner, the bus probe has no build, the ladder run was never queued (and needs the
ROAD spot, a second scene and a save backup); item 4 is parked indefinitely while the count numbers
sit unused for their stated purpose. The user's time is spent on a gate that cannot open.

Smallest fix: either add the three stages explicitly to 4.1 (preventing mechanism design, refute,
build; GPU-side bus probe as its own diagnostic arm; the ROAD ladder run as an S1 output in the
run plan), with owners and order, or restate item 4 as "BLOCKED, not scheduled" and name the three
deliverables as the release condition. Also correct item 2's S1 description to name the ladder run
and the RelevantDone procedure, which S1's own design says it must produce.

---

## P1 FINDINGS

### P1-1 The "one baseline" is a crosswalk plus labels; the comparison is left undefined

The design's answer to machine and scene drift is 2.6 (the crosswalk) and "every number carries its
run id, scene, config and draw count" (2.5, 3.13). The crosswalk joins block identity; it does not
join configuration. His per-block numbers were taken with his tracking set; ours with ours
(unified_back 1 and the banked switches change which GPU-RO pieces are declared and therefore what
the asks and copy-back are). Two rows joined by base and length but measured under different switch
sets are not comparable, and 2.5 already concedes that his 10.2 to 10.9 ms copy-back and our
union-corrected prize must not be compared across scenes.

Concrete sequence: the joined table is printed; the team reads "his 1e8649f 7.6 to 8.0 ms" beside
our row; the numbers differ by config and scene; someone sums or ranks them; the plan inherits a
false attribution. The 35 to 25 ms claim cannot be reproduced from this table because the table has
no run recipe for the reproduction.

What would make it reproducible on the combined baseline (the concrete recipe the design should
carry):
1. Freeze both revisions (port-map-response P1-1): the contributor's native-backend head plus its
   uncommitted changes as a named commit, and the our-side combined baseline as a named commit.
2. Obtain his run card for rdma1/2, rcopy2, rwc1, rmovers1: spot coordinates, clock, list count,
   save, full switch set, draws and whether draws were matched. findings-exchange section 10 asks
   for this; the design should make it a named deliverable of the exchange, not an assumption.
3. Reproduce as an OFF/ON ABBA of the host pool on ONE tree (the combined baseline), at HIS spot
   with HIS switch set and list count, matched draws, and at OUR shop spot with OUR set, matched
   draws. The quantity to reproduce is the delta, never the absolute 25 ms.
4. Require the crosswalk to confirm that the row served by the pool is the same reservation
   (base plus length is the primary join, because the alloc-caller RVA capture may miss
   commit-time sites; see P2-4).
5. Mark every joined row COMPARABLE or NOT COMPARABLE in the table, with the reason. Without the
   marks the table is a collection, not a baseline.
Smallest fix: add a "run card" subsection to 2.6 with the five fields above and the reproduction
recipe, and a rule that no cross-branch comparison is drawn from two rows whose switch sets differ.

### P1-2 The rpart3 I_Lim is defensible but the justification cites the wrong implementation

Section 3.10 labels the driver constraint I_Lim and justifies it with the substitution ("it never
lets the five pieces exist, so there is no PC-beside-card split to refuse"). That answers a
different question. The substitution is a whole-reservation alternative home; it does not implement
the refused operation (one reservation with PC and card pieces). The implementation that actually
moved a piece to the card is named in the design's own first sentence, "as RING_CARD did": a new
buffer plus pointing the guest globals at it. That is the evidence for I_Lim (a different
implementation does it), and its cost was our CPU reads (the 800 ms lesson), which is a separate
I_Lim, not the placement refusal.

Second defect in the same area: 3.8 attributes separate homes per piece to the placement lookup
("his G-9 = our whole-buffer finding: placed_for requires start+len <= placement.end()"), while
3.10 attributes the same thing to the driver refusal. They are different constraints and need
different fixes: a finer lookup (S3) cannot create a legal mixed backing if the driver refuses one,
and a driver refusal is not removed by a lookup change. RING-ROUTE's S3 is a same-home finer serve,
which is legal, but the design's 3.8 sentence ("separate homes per piece ... need a code change in
his placement lookup") understates it: separate homes need BOTH a relocation (new buffer, globals
repointed; the rpart3 workaround) AND the finer lookup.

Smallest fix: cite RING_CARD as the implementation that achieves the move and the CPU read cost as
the reason it crawled; say that S3 serves sub-ranges of ONE home, not a mixed home; state that
separate homes per piece require the relocation plus the lookup; keep the H_Lim decider (a card
test refusing every mixed form even with a new allocation, plus an architectural argument) as
written.

### P1-3 The count arm's reservation lookup allocates and locks on every call

Section 2.1 says per ask the counter records the reservation via `memclass::pieces` (:263). Section
2.8 says "No per-step allocation (the CPUONLY-COUNT review P1 lesson)" and "the per-call cost is one
atomic add + a reservation lookup".

CODE: `memclass::pieces` (memclass.rs:263) takes `RECORDS.read()` (an RwLock) and builds and
returns a `Vec<(u64, u64, usize)>`, so every call allocates and every call contends with the write
lock that allocation and release take (memclass.rs:139, 188, 226). Called per ask, it is thousands
of allocations and lock acquisitions a frame, against a writer that runs at allocation time. That is
exactly the shape the design says it avoids.

Concrete sequence: the count arm is on during a measured phase; an allocation on the submitting
thread takes the RECORDS write lock; the ask path's read lock is held across a BTreeMap walk and a
Vec build; the submitter stalls behind allocator-sized contention that the old path did not have.
The printed self-cost (an Instant pair around the counter) does not see the time lost on the other
thread, which is why the A/B and the self-cost can disagree.

Smallest fix: add a non-allocating single-record lookup (`class_of(addr) -> Option<(base, len,
class)>`, one `BTreeMap::range(..=addr).next_back()` under the same read lock, no Vec), and use it
in the count path; keep `pieces` for the copy paths that need the cut list. Re-state the per-call
cost honestly as "a read-locked range query", and add a must-fail that the count path performs no
allocation (a test allocator or a capacity assertion in a unit test).

### P1-4 The S2 MS BAR cannot be computed from the counts as specified

The MS BAR is "pool share of asking + guard + compare greater than 1.5 ms" (3.2). The block count
measures asking ms (2.1) and counts guard faults per block with no time (2.2: "record (block, frame,
open-page flag)"), and it reports copy-back bytes and scanned bytes (2.3) with no named compare ms.
3.2 says the share is S1's, while 4.3 says step 1's launch answers it. So the bar's guard term and
compare term have no named instrument in the stage that is supposed to produce the bar.

Concrete sequence: the count launch runs, the line prints asking ms per block, faults per block, and
copy-back split, but no guard-handler ms and no compare ms; the team either reads the bar as met
from the asking term alone (a false go) or cannot compute it and runs another launch.

Smallest fix: add the VEH handler's us to 2.2 (the handler already exists) and the shadow compare
ms to 2.3 (the compare sites are already timed in the frame path), or state explicitly that the bar
is computed by joining step 1's asking ms to S1's guard and compare ms in the same run, and name
which line carries each term. Must-fail: a fold where guard ms and compare ms are zero and asking is
just above the bar MUST NOT green-light S2.

### P1-5 The descriptor residual has no ms ceiling, and the build order still implies the census removes reads

The design correctly refuses to claim the builder-hook lever (3.9) and re-scopes to the within-list
SAME_ENTRIES lookup, count first. But the residual's ceiling is stated only as "up to 256 5-tuple
comparisons per entry bind, ~7M comparisons/frame" (3.9). That is an operation count, not a
time bound, and the average scan depth is unmeasured; the one-commit hash set has no stated prize.

More important, build-order item 6 says the step-8 gate is "the ring CPU reads removed
(read_unaligned census + desc lever)". Section 3.8 says the opposite: the census only measures, the
read-removal lever is unproven and step 8 is conditional on it. The order text reintroduces the
withdrawn expectation.

Smallest fix: (a) in the 5a count, time the SAME_ENTRIES scan itself (comparisons and ns inside the
scan, not a table lap that includes the make and the mirror), so the ceiling is measured, not
inferred; (b) in 4.1 item 6, replace "(read_unaligned census + desc lever)" with "an unproven
read-removal lever; neither the census nor the 5a count removes a read", and mark step 8 U_Lim until
such a lever exists.

### P1-6 The 340 heap hooks are not ours, and the exchange package omits them

Section 3.3 says the hooks are "in build-up4526 (victory-loader/src/heap_sites.rs,
descriptor_sites.rs) and the reference wt_native", and 3.13 assigns the mechanism to OURS. CODE:
build-up4526 is a worktree on branch `up/4526` with upstream remotes (ad3lre/victory-nvidia-8gb and
others), head by an upstream author. It is not our line. The board line that reads the port map
records "340 heap hooks THEIRS", and the port map's HAS/HAS-NOT table says the contributor has them
and the Mangrove branch does not.

Concrete sequence: the table says OURS; the port is read as a port from our own worktree; the
provenance is lost; the exchange package (3.12) has no row for the hooks, so the contributor is not
told his work is the source of step 3 and the do-not-repeat and exact-byte rules are handed to him
as ours.

Smallest fix: mark the hooks as THEIRS in 3.3 and in the table (owner OURS as the integration, but
the implementation source is the contributor's or an upstream fork's), add a 3.12 row ("340 heap
hooks, THEIRS, source build-up4526 up/4526 and reference wt_native; we port behind exact-byte
windows; a different build is refused"), and keep the requirement that the byte window check is the
authority, not the guard log.

### P1-7 The garlic/BAR duplicate is pre-decided against the user's own "pick by measurement", and the evidence is misattributed

Section 3.4: "KEEP ONE IMPLEMENTATION (the user): use our BAR pools for 5eb1fc2, which runs well
there on ours." The port map says the card-memory pools (VICTORY_BAR_POOLS) and the 5eb1fc2 trials
are the contributor's, and our side has onion/garlic, not BAR_POOLS. Our nearest card-memory arm,
WC_BAR, is measured and did not place for 5eb1fc2: the second-arm run placed nothing because the
read census showed our own translation reads, and the size-arm runs did not move the scene
(board lines 2690 and 2694). So "runs well there on ours" is THEIRS evidence relabelled as ours,
and the user's "pick one by measurement" (port map, last paragraph; board 2917) is replaced by a
pre-decision.

Concrete sequence: the row is accepted; 5eb1fc2's card home is scheduled on our garlic/WC_BAR;
the first run reproduces the census refusal (our reads), and a month is spent re-implementing what
the BAR_POOLS runs already measured.

Smallest fix: change the row to "candidate home: card memory for 5eb1fc2; implementation to be
picked by measurement on the combined baseline (our garlic/WC_BAR against the contributor's
BAR_POOLS), with the CPU-read census proving zero reads including raw descriptor reads". Keep the
user's "one implementation" rule, but the pick is an output of the measurement, not an input.

### P1-8 The quiet row is blocked on AllocRecord, which is not built

3.13 lists quiet-after-first-fill as OURS, keyed on the AllocRecord generation, with DUPLICATE
"potential (HIS quiet)". AllocRecord v1 is a design, not a build; quiet is therefore blocked on
order 1. The row reads as if quiet is a ready option.

Smallest fix: status column entry "blocked on AllocRecord v1 (ALLOC order 1), not before V1 lands";
state that the contributor's quiet (if it exists) is evidence for the design, and that our quiet is
the target only because the generation key is ours. A row that is blocked must say so.

### P1-9 The "one launch answers many questions" claim does not cover the S2 gates

4.3 lists what step 1's launch answers (asks, faults, copy-back split, settle intersection,
5eb1fc2, crosswalk, descriptor-read census, canary cost). The S2 gate also needs the ROAD ladder run
(a second spot, the road save backup, the artifact scene), the RelevantDone identification
procedure, the epoch witness counters and the GPU-side bus probe. None is in the step-1 launch, and
the ladder run in particular cannot be a shop phase.

Smallest fix: state the launch count honestly in 4.3: one shop count launch for the block count and
the joined shop counts; one road ladder launch (S1 output, S2 gate); one GPU-side bus probe arm;
one canary phase. The user's day is the scarce resource, so the plan should say "three to four
launches before S2 can be judged", not imply one.

Cost in build time and run time (the brief's question, answered with what exists):
- Run time is not stated anywhere in the design. The only duration it quotes is the overhead A/B
  (25 to 40 s x4 ABAB, 2.8). A count phase needs a steady shop window plus the road transit for the
  picture rows; the LATE and canary phases need their own windows. A phase table with durations
  (and a stop line per phase) is missing.
- Build time is not stated either. The joined batch is six integrations from separate worktrees
  (block count, S1, instruction-book stage A, DESC stage 1, ALLOC C0, LATE count), several of which
  touch the same regions (host.rs, watch.rs, host/send.rs), plus the counted hot-load wrapper at
  eight or more sites and the new alloc-caller RVA capture. MAX must read the joined diff before a
  run. This is not a one-commit count handback, and the design should say so, or narrow item 1 to
  the block count alone and give the other count stages their own exe and review.

### P1-10 The road spot is being made a co-equal matched-draws A/B bar before its noise floor exists

3.13 promises "matched-draws A/B at the shop front AND the road spot". The canonical fps bar is the
shop (the standing memory note); the road spot is the artifact scene and a picture point. There is
no road A/A noise floor in our notes. Two fps bars from one launch doubles the measured time and
invites a road delta that is scene drift.

Smallest fix: keep the road spot as a HARD picture bar (both goals, as written) and an optional
second fps point until a road A/A has measured its noise floor; state which rows are fps-resolved
and which are picture-only.

---

## P2 FINDINGS

- P2-1 Canary arm placement. 2.7 says the canary is a separate diagnostic arm; 2.8 and 4.3 make
  step 1 measure the canary's cost. Say which phase carries it and that the canary phase is not the
  plus or minus 0.5 ms block-count arm. Its snapshot bytes and reads belong in their own cost row.
- P2-2 The read_desc wrapper. 2.6 routes the hot descriptor loads through a counted helper that
  must perform the identical unaligned read when off. State how the OFF path is proven identical
  (a cfg/const-generic that compiles to the same expression, checked by a disassembly or a baseline
  A/B), because a hot-load refactor can change timing even when it changes no byte, and the ON/OFF
  A/B cannot separate the wrapper from the counter.
- P2-3 Refinement targets. Section 4.4 is concrete for the two existing mechanisms and vague for
  the proposed ones: the high-address route has no candidate function name and no spec formula
  ("a NEW own bound" is not a shape); quiet and reader-triggered fetch name no function. The
  substitution row names `placering.rs`, which is not in build-l5-pb14 (it is a RING-ROUTE side
  branch file); either cite it side-branch or name the baseline file (xmem.rs and the placement
  module actually present). The high-address route IS correctly a new target, not a relaxation, so
  the organizational decision stands; only its concreteness is short.
- P2-4 Per-block row key. memclass cuts by protection class, so `pieces` returns (reservation,
  class) pieces. "One row per block" is ambiguous; define the key as (reservation base, class) with
  a per-reservation total, or the 5eb1fc2 row will be several rows under one name. Related: make
  base plus length the primary crosswalk join, and the alloc-caller RVA capture the fallback,
  because placeholders and commit-time sites can miss the capture.
- P2-5 ASK_FLUSH classification. The design hands ASK_FLUSH to the contributor as banked, while
  the published release classified it a zero-copy dependency and excluded it (board 2922 note). The
  design should note that conflict and that the decoupling work (3.5a) is what makes the hand-off
  true.
- P2-6 The copy-back row calls the contributor's L0 card-copy of dirty runs a DUPLICATE of our
  merge. They are different mechanisms (his route replaces copy-up with a card-side copy of dirty
  runs and keeps asking; ours merges the landing). The row should say so; marking it a duplicate
  risks discarding a measured neutral route on a false equivalence.

---

## PER-MECHANISM RULING ON THE OWNERSHIP TABLE (3.13)

| Row | Ruling |
|---|---|
| Placement / substitution | NOT JUSTIFIED AS WRITTEN. OURS is unbuilt and HELD; HIS is working and measured. Add incumbent and status; owner moves on a measured replacement on the combined baseline. Add the release condition. P0. |
| Garlic / BAR pools | NOT JUSTIFIED AS WRITTEN. BAR_POOLS is the contributor's; our WC_BAR did not place for 5eb1fc2. The user's rule is pick one by measurement; the table pre-picks. P1. |
| Asking | JUSTIFIED. Ours is banked and implemented. Note the release-exclusion conflict (P2-5) and keep the decoupling requirement. |
| Descriptor memo / translation | JUSTIFIED. Ours is implemented and measured; his lever is withdrawn; the residual is count-first. |
| Copy-back / landing / title-wins merge | JUSTIFIED for the merge. The DUPLICATE label on his L0 dirty-run route is wrong (P2-6). |
| Guard / write-fault hooks + ledger + canary | PARTIALLY JUSTIFIED. The ledger and canary are ours; the 340 hooks are the contributor's/upstream's (P1-6), so the row must say ported, not ours. |
| Late-write safety (CAS + AllocRecord v1 + placed declaration) | JUSTIFIED. No duplicate; his paths must consume it. The count-stage consumer has P0-1. |
| L0 span gate + formal verification | JUSTIFIED. Verified, ours; the high-address route is correctly a new target, not a relaxation. |
| Quiet-after-first-fill | NOT READY. Blocked on AllocRecord v1; the row needs a status (P1-8). |
| (missing) Lowprivate substrate | MUST BE ADDED. Ours, working, the incumbent home for the same reservation as the host pool; mutual exclusion with the pool check first (P0-3a). |

---

## WHAT I COULD NOT BREAK

- The count-first order and the fix-arm gate (build order items 1 and 2 before the behaviour
  stages; the late-write fix arms before any perf fix that adds a late-write path; independent
  review of the revised design and the built diff before any run). The text states the gate.
- The 2.5 double-count resolution. The code shape supports it: the relay path's COPY_BACK[0]
  includes the fetch wait (COPY_BACK_WAIT is added inside relay_card_back and card_back), the
  non-relay settle counts the card wait separately, and the submitter's settle wait runs during the
  relay landing. Counting the union once, never the sum, is the right fix, and the "necessary versus
  removable" split is correctly narrowed to the unrelated-writer landing and decoupling.
- The withdrawal of the builder-hook lever as a perf claim, with the 0.66 ms make ceiling, the 4.8
  percent genuinely new population, the three memos (table_same, fresh_tables, quick on by default)
  and the per-list slot lifetimes. I re-read the revision's evidence and the run line; the
  re-scope to a count-first SAME_ENTRIES measurement is the honest residual.
- The rpart3 I_Lim CLASS (only its justification, P1-2). A refusal by one implementation is not
  architectural; the new-buffer route and the substitution both exist; H_Lim is reserved for the
  card-test-plus-architecture evidence the design names.
- The high-address route as a NEW target with its own spec, refinement, mutants and both-witnesses
  control, with l0_span_allowed kept intact. That is the correct answer to the PB-14 question.
- The picture-goal pairing rule. 4.2 states it and the plans execute it: ALLOC sec 11 pairs the two
  rows at both spots with the G3 and canary mechanism rows; LATE sec 10 pairs them with the injected
  controls run before the game and the counters read in it; the count stage uses the instrument-live
  positives. A clean picture with a canary FAIL or an unfired injection is explicitly not a pass.
  The one gap is the heap-hook stage, which has no written judgement plan yet (P2, plan owed before
  its run).
- PB-13 as the only H_Lim, and every other limit labelled I_Lim or U_Lim. I found no
  impossibility claim to correct.
- The 35 to 25 ms provenance in 3.2: correctly THEIRS, MEASURED at the beach on the reference line,
  not transferable by assertion. The error is elsewhere (P1-1, P1-7), not in that label.
- The refusal to promise 10 ms at the shop and the pre-registered S2 bar. The bar's components are
  the gap in P1-4, not the intent.

---

## LIMITS OF THIS REFUTE

- Documents and read-only code only. I did not build, run, or time anything. The overhead numbers
  I cite are the ones our own notes measured (CPUONLY-COUNT-RUN-1) or the code's own comments (the
  30 to 70 us resetting ask); I did not measure the new counters.
- I did not re-derive the contributor's per-block numbers; they remain THEIRS. The crosswalk is a
  step-1 output and remains U_Lim until the run card arrives.
- I did not read the whole of RING-ROUTE, INSTRUCTION-BOOK or the DESC-TABLE refutes; I read the
  sections named in the sources line plus the stage and answer sections. A finding that contradicts
  a section I did not read is a finding against my reading, not against the design, and should be
  checked in the text before it is answered.
- The LATE re-ask's exact byte-level consequence depends on the journal's epoch coverage in a way I
  traced but did not prove end to end (the `answer_ahead` / `note_found` interaction). The P0 fix
  (a no-kernel peek) removes the dependence on that proof; the must-fail test is what settles it.
- No new H_Lim, no impossibility, no behaviour stage licensed. The count stays count.