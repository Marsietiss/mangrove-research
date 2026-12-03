# MAX-RESENDFIX-1: the resend route (2026-11-30)

Design only. No code changed, no game run, no build. Read-only source: `W\build-max-batch9d` (exp/max-batch9d 453b55735),
counters in `W\build-max-stretchroute` (0914575fb), judged code in `W\build-exp-stretchcap` (802811a17).
B = `build-max-batch9d\crates\victory-gpu\src`, SR = `build-max-stretchroute\crates\victory-gpu\src`.

## Kit and contract (first)

Kit: GDKX 10.0.26100.9661, `[kit-dir:52e6d8ab]`. Pages looked at again today: the GPU synchronisation overview
(`[kit-ref:3f277511]`) and the queue execute page
(`[kit-ref:a0fa9fb2]`); the rest through our own-words notes
SY-1/2/3/8/9 and MEM-5/12 (`build-gdkx-findings\docs\gdkx-findings\`). Nothing copied. The kit is silent on host copies.

Contract answer, own words:
- The console has one copy of each byte. Frame N's shader store into X changes that byte when the work executes.
- Frame N+1's draw that reads X, with no CPU store between, sees N's GPU output there, and the title's own bytes where
  N's shaders stored nothing.
- What orders them: the queue runs work in the order given (SY-2), and visibility of a store to a later read comes from
  the sync points the title puts in its own stream (barriers, end-of-shader/end-of-pipe fences, partial flushes; SY-1,
  SY-3). Across queues only fences order (SY-8). CPU timing plays no part: the title may record N+1 while N is on the GPU.
- For us: a reader's host copy must get the writer's bytes by a copy on the card queued behind the writer's lists, or
  title bytes only after that flight has landed. Title bytes from before the landing have no console counterpart (MEM-12).

## What the code does today (mode 1, the launchers' setting)

1. A refresh step of copy R under another copy W's flight in the air is planned on the card: `plan_from_writers`
   (B\host.rs:10506) takes the step refreshes (`effective_refreshes_with`, :5723; raw steps in mode 1), `card_refs`
   (:5156) cuts them to W's declared ranges (`Line::by_copy`, :4431, built from each flight's `back`, :10039 / :9750;
   the same set `card_steps::writers` reads, B\host\card_steps.rs:375).
2. The prelude list copies W's buffer into R's, behind the upload of the card copies (`card_before`, :11073) and ahead
   of the submission's lists (`record_from_writers`, :10653). Each copied range is marked on R: `card_ahead`
   (B\shadow.rs:5292, called at B\host.rs:10720; table `AHEAD`, B\shadow.rs:3789) with the submission's fence value and number.
3. The next refresh of R whose range meets a mark: `update_around` (B\shadow.rs:5797) leaves alone what `held_in`
   (:5324-5370) returns, then `resend_ahead` (:5379-5411) takes every other marked part, copies **title memory** over it
   (`copy` -> `copy_now`, :6237) and sends it whole. The mark is gone.
4. What `held_in` holds in mode 1: nothing for a copy in the card's memory (:5331-5334); for a window in the PC's memory
   only while the fence is below the mark's value, or a flight numbered **below the mark's own submission** writes the
   range through another copy (`older_writes`, B\host.rs:5303, `*n < number`).

Holes that follow (by reading, not measured apart yet):
- **H-gap.** `refresh_front` (B\host.rs:13954) refreshes one **bounding box** per copy (`front_spans`, :13517-13555:
  min from, max to of all its steps). The frame line shows 0.23 MB of step refreshes "spanning 26.6 MB". `resend_ahead`
  takes every mark in the box. The plan covers only the steps. A mark in a gap is replaced by title bytes and nothing
  copies the writer's bytes again.
- **H-later.** A flight numbered at or above the mark's submission (this frame's writer pass) does not hold the mark.
  The code relies on "it gets copied again", which is true only where a step covers the range.
- **H-window.** For a 4 MiB window (#36 at 0x948800000, #561 at 0x98bc00000 are windows) the resend is a CPU store in
  place into the memory the card reads, at preparation time, not queue-ordered.
- Readers without steps exist: the bindless heap pass refreshes all heap buffers once per frame (B\draw.rs:2763-2815),
  so later submissions of the frame read those copies with no step and no plan.

## What counter L does and does not prove (read before building)

- SR\stretchroute.rs:730-737: a resend entry is **never** counted as served, also when the same submission copies the
  writer's bytes over it on the card right after (step-covered range). For a copy in the card's memory that order
  (upload, then prelude copy) makes the resend harmless. The frame line shows 30.4 card copies and 30.4 marks taken
  whole per frame: one resend per card copy. So L-resend is an upper bound; part of it is this pattern.
- SR\stretchroute.rs:577-585: a landing uses the lowest flight number of its batch per copy, so bytes written by a
  later flight of the same batch count against a give made between the two flights.
- Under the gate L = 0 while 5.7 marks per frame are still resent and 85.7 runs served: the gate removes the overlap,
  it does not show that the resend bytes were the visible ones.
- **Judged history that bounds the hope.** refresh_from_writers 2 plans the whole box and holds planned window ranges
  (`PLANNED_AHEAD`, B\host.rs:5348, :11011): by reading it already gives no title bytes under a writer. It stretched
  (28 Nov cap 512, 29 Nov run 155159 cap 64). RESEND_SPLIT + stretch_fix 1/2 stretched in 155159 too, and so did mode 0 +
  waits, which has no marks at all. Counter L was never read in those modes. So L-resend -> 0 is necessary for this
  route, and may not clear the picture.

## Design

**Picked: (A) serve from the writer on the card, with a plain hold where the card cannot serve. No CPU wait added.**

Why not (B) alone: holding and waiting for the landing is the judged RESEND_SPLIT shape; with 256 lists in flight a
range that is declared every frame never becomes free, and a wait is the gate's cost again.
Why not (C): for a window the first send is the in-place store that in-air lists read (the bug itself); for a card copy
it doubles bus traffic and the submission's own lists still read the stale bytes unless (A) follows anyway.
Why (A): it is what the contract says (the reader sees what earlier queue work wrote), it uses the existing prelude
list and its queue place, and it costs no wait.

### Switch

- Live `resend_owner` / `VICTORY_RESEND_OWNER`, values `0 | count | 1`, default 0. In `perf::ALL` and the menu, so the
  control port / MCP `set_switch` can flip it in one launch.
- 0: one relaxed switch read in `resend_ahead` and one in the plan's input; same bytes, same marks, same lists.
- count: the old path unchanged, plus the give-site counters below (the baseline phase).
- 1: rules R1-R4. Active only with refresh_from_writers 1 or 2 (marks exist only then).

### Rules (value 1)

- **R1 snapshot.** Once per submission, under the submission lock, where `fence_before_refreshes` is taken
  (B\host.rs:11003-11007: after every wait of the submission, before `refresh_front` at :11016): S = clone of
  `line.by_copy` (flights in the air and being landed) plus `LANDING_FLOOR`. Cached per submission number like
  `HELD_LINE` (B\host.rs:5342). Built only if `any_ahead()` (B\shadow.rs:3795). Never a try-lock, never skipped.
  If something is being landed that `by_copy` no longer lists (the settle path clears it first, B\host.rs:10294), every
  mark counts as under a writer.
- **R2 the title resends only what it owns.** In `resend_ahead` (B\shadow.rs:5379) the taken set is cut by S: a part
  that any other copy's unlanded flight declares (any number below the submission being prepared; texel copy-backs too)
  is not taken, gets no title bytes and stays marked. Both memory kinds.
- **R3 served from the writer.** The plan's input (B\host.rs:10513) gets, beside the step refreshes, `marks ∩ box` of
  each refreshed copy that has marks. `card_refs` turns the parts still under a writer into card copies in the same
  prelude list, behind the upload and ahead of the lists; `record_from_writers` re-marks them with this submission's
  fence value and number. Cap per submission: 256 ranges / 1 MiB of gap marks; over it, R2's hold only (counted).
  Refused by `card_refs` (two writers for a byte, texels, own writes, outside the writer): a step-covered range waits
  as today (B\host.rs:10899-10904); a gap range is held.
- **R4 planned ranges get no title bytes.** The `PLANNED_AHEAD` guard (B\host.rs:5348-5385, :11011) is armed at value 1
  in mode 1 too and honoured for card-memory copies as well: neither `update_free` nor the resend writes a range this
  submission copies from a writer. For a window this removes the in-place store under in-air readers; for a card copy
  it saves the upload. The mark stays, so the range goes up whole once the title owns it.

### How it differs from what was judged

- **RESEND_SPLIT=1** (build-exp-stretchcap, `resend_cut` host.rs:4518, shadow.rs:4935-4945): cut every update by the
  line under a try-lock (skipped when busy), marked the cut and left the bytes stale "to the card plan or the landing".
  A gap was never copied from the writer. Here: fixed snapshot, only marks are touched, and a held gap mark is
  **copied again from the writer in the same submission** (R3) instead of being left.
- **refresh_from_writers 1**: gap marks are resent from title memory; flights numbered at or above the mark do not
  hold; card copies have no hold. All three closed.
- **refresh_from_writers 2**: plans every declared byte of other copies in the box, marked or not (measured 1,679 KB in
  39 copies, 985 KB held, about +6 ms against mode 1 on 28 Nov), and its hold still ignores flights at or above the
  mark's number. Here: mode-1 plan plus marked gaps only (today 20 marks, 70.7 KB marked at a time).
- Honest overlap: for the bytes a reader ends up with, value 1 reaches by reading the same end state as mode 2 at
  mode-1 cost. If mode 2's stretch came from this route's leftovers, the leftovers are H-later in mode 2's hold, which
  R2 closes. If it did not, this fix lowers L and leaves the picture.
- **PICKED_WRITES, CARD_ALL + WINDOWS_OWN, block_gate**: not used, not implied. No title thread waits; no new copy side.

### Invariants

- I1. A copy gets title bytes for a marked range only if no flight below the submission being prepared, in the air or
  being landed, declares that range through another copy.
- I2. Otherwise its bytes there are, behind this submission's prelude, the writer's buffer bytes at that queue point
  (served), or exactly what they were (held). Never title bytes.
- I3. Only a title resend under I1 removes a mark.
- I4. S can only be more careful than the truth: flights join the line only under the submission lock, which the
  preparing thread holds; a flight that lands meanwhile still has its output in its buffer (the title-wrote test,
  `from_writers_stale`, B\host.rs:10593, stays in front of every plan).
- I5. No new wait, no new lock order (the line's lock outside the table's, as B\shadow.rs:5353).
- I6. Value 0 is byte-identical (test below).

### Counters that prove it in game

Exact at the give site (no landing match needed), one frame line on `victory_gpu::host`, values count and 1:
`resend owner per frame (VICTORY_RESEND_OWNER=v): marks met; resent, the title owns them a (KB); under an unlanded
writer: copied again by this submission b (card / window, KB), not copied again c (card / window, KB; in a gap g, no
plan p); held h (KB); served in gaps s (KB, copies); over the cap x; oldest held (submissions); snapshot us; step
refreshes under an unlanded writer neither planned nor waited rf (KB); most: #reader under #writer`.

- With count: **c** is the true hole and **b window** the in-place store under in-air readers. If both are 0 at
  throttle 0, the resend route is a counter artefact: stop the run there (STOP-RUN), do not judge by eye.
- With 1: c = 0 and b window = 0 by construction; h and s say what replaced them.
- Counter L, corrected in the same build: a resend entry of a card-memory reader is served when a served entry of the
  same reader, same submission, from the landing copy lies over it (SR\stretchroute.rs:730-737); note per-flight numbers
  in a landing batch if cheap (:577-585). Target at throttle 0, cap 256: L resend from 199-322 runs to about 0
  (under 5 runs), L total under 30.
- Cost bar: snapshot + mark listing + gap copies under 0.3 ms of preparation per frame against the count phase;
  "waited for the writers" must not rise (today 0.12 waits, 0.30 ms per frame). Expected about 0: at most 256 extra
  `CopyBufferRegion` a submission against about 150 KB of resend copy and upload saved per frame.
- One launch, all flips live: shop front, cap 256, throttle 0: count 30 s -> 1 30 s (user's eye) -> count 20 s ->
  refresh_from_writers 2 with count 20 s (L and c in mode 2 were never read; this is a counter reading, not a second
  picture verdict) -> back. Stack it into the next batch exe, not a run of its own.

### Reproducer (fails on the old path)

`B\shadow.rs` tests, beside `:7250-7285` (unbacked window and card copies, `fence_seen_for_tests`,
`landing_floor_for_tests`):
- `a_mark_under_a_later_flight_is_not_resent_from_title_memory`, for a window and for a card copy: title memory holds
  OLD at X; the reader holds WRITER bytes at X and a mark (X, done 10, number 42); the snapshot holds a flight numbered
  43 of another copy that declares X; fence seen 20. `update` of a box that has X as a gap.
  Old path: `held_in` is empty, the reader's X becomes OLD and the mark is gone -> the assertion "X still holds WRITER
  bytes and is still marked" fails. Value 1: passes, held +1.
  Then the flight leaves the snapshot and title memory gets LANDED: `update` resends X whole, reader == title, mark gone.
- `marked_gaps_are_planned_from_their_writer` (B\host.rs, beside `card_refs` tests :7441-7488): steps [a,b) and [c,d) of
  one copy, a mark in (b,c) under writer W -> the plan holds a card copy W -> reader for the mark; over the cap -> none.
- `switched_off_nothing_changes`: the first scenario at 0 gives the recorded old bytes, marks and plan.
- 500 seeded interleavings of give / send / land against a one-memory model: at 1, zero reader bytes older than an
  unlanded flight below the submission; at 0 the count is above zero.

### The remaining refresh-route part (8-26 runs, 0-0.7 KB)

- R2 does not touch `update_free`. R4 removes the in-place title store under a planned range (the part L shows as
  "served" for windows).
- The unserved rest has three sources by reading: the counter's oldest-flight rule; plans dropped after the line moved
  (0.27 per frame, B\host.rs:10617-10636); a plan that finds `by_copy` empty while a settle is still landing
  (B\host.rs:10516 has no `LANDING_FLOOR` look). Under value 1 the last one becomes a wait instead of nothing.
- The new `rf` counter measures the rest exactly. If rf stays above 0 with value 1, the next step is to plan those
  steps from the writer too; cutting `update_free` without serving would be RESEND_SPLIT again and is not proposed.

### Per pair or general

- General geometry, stable ids. Across the 130 active frame lines of run 145226: #36 <- #31 in 127, #3469 <- #3425 in
  125 (resend) and 90 (refresh, unserved), #561 <- #34 / #3284 / #3282 in 52 / 47 / 45.
- #36 and #561 are 4 MiB windows; their writers are small title buffers inside them (#31 0x948a01c20+0x8000; #34, #3282,
  #3284 0x1910 bytes each at 0x98be7xxxx; #3280 0x5000). The same reader and writer every frame because the title keeps
  the buffers at the same addresses, not because of the ids.
- Ids are per run (creation order) and other pairs appear in other phases (#3755 <- #3892, #702 <- #4320 under the gate).
  No rule keyed by a pair; the rule is "a marked range under another copy's unlanded declared writes".
- #3469 / #3425 never reached the top four of the under-others line, so their spans are not in the log. That pair also
  shows unserved refreshes, so it is the first one to read in the new line.

## Risks and open points

- The picture may not change (see "Judged history that bounds the hope"). The count phase decides in 30 s whether the
  true hole (c, b window) exists at all.
- R3 gives bindless readers later in the frame the writer's bytes as of each submission that boxes the mark, not as of
  the heap pass. That is the contract's order, and it is a visible change of timing; the cap falls back to the hold.
- In-place title stores into windows for bytes the title owns, under in-air readers (MAX-STRETCH-ATTRIB-1 #2), are not
  touched here.
- Branch for the build: exp/max-resendfix from exp/max-stretchroute (WORKBOARD 14:58). Nothing committed by this step.

## Refute (independent)

Read-only pass over `W\build-max-batch9d` (453b55735) and the counters in `W\build-max-stretchroute`. No code, build, run
or commit. B = `build-max-batch9d\crates\victory-gpu\src`.

**Contract first (kit 10.0.26100.9661; our notes SY-1/2/3/8/9, MEM-12; own words, nothing copied).**
- One memory, one copy of each byte. Frame N+1's draw or dispatch that reads X, with no CPU store between, sees what
  frame N's shaders stored there, and the title's earlier bytes where they stored nothing.
- Order: on one queue the work runs in the order given. Whether an earlier store is visible to a later read is settled
  by the sync points the title put in its own stream (barriers, end-of-shader and end-of-pipe fences, flushes). Across
  queues and engines only fences order. The CPU clock orders nothing: N+1 may be recorded while N is on the GPU.
- For us: a reader's host copy may hold (a) the writer's bytes as of the reader's own place on the queue, or (b) title
  bytes taken after every earlier flight that writes them has landed. Nothing else has a console counterpart.

**Verdict: BUILD WITH CHANGES.** Build the counters and the switch; value 1 only with C1-C6; the eye phase only behind
the gate in C7. Without C1-C4 value 1 does not keep its own invariants.

**What holds (checked).**
- H-later, H-gap, H-window are real in mode 1: `held_in_with` returns nothing for card copies (B\shadow.rs:5331-5334),
  `older_writes` counts only `*n < number` (B\host.rs:5303), `resend_ahead` takes every mark in the range it is given
  (:5379-5411), the store is in place for a window (`copy_now` :6237).
- The only callers of `resend_ahead` are `update_around` (:5828, :5830); `Shadow::update` is reached only through
  `Host::update` (B\host.rs:13853). A rule inside `Shadow::update` covers every route.
- Order on the card is right: one direct queue carries flights and the prelude (:10654-10661; published path :10144 in
  fence order), the prelude sits behind `card_before` and a UAV barrier, and a flight joins the line while its
  submission lock is still held (:10036-10039, :10218-10221), so everything in the line is ahead of the prelude.
- The reproducer does fail on the old path (window and card copy).
- L never counts a resend as served (SR\stretchroute.rs:730-737, `_ => false`): the artefact warning stands.

**Defects, each with the change required.**
- **C1. R3 cannot fire where it is needed.** `plan_from_writers` is called only through `under_others_do(found, ..)`
  (B\host.rs:10877-10880); `found` comes from the raw steps in mode 1 (`refreshes_for_submit`, :5753-5762). A submission
  whose steps are not under a writer but whose box holds a marked gap never plans, so the mark is held and nothing
  copies it. The same holds for the second plan at :10951 and the early return at :10516.
  Change: list "marks in the boxes, under a writer" before the gate, OR it into `found`, hand it to both plan calls.
- **C2. A gap piece can make the whole submission wait.** The plan is all or nothing: `card_refs(..)?` (:10539), Outside
  (:10541), `refreshed_refused` (:10543), SameBuffer (:10559, :10571), NoWriter, and one stale flag for the whole plan
  (`from_writers_stale` :10593-10611 -> `Checked::Wait` -> `wait_for_other_writers`). The design says "a gap range is
  held"; the code path it names gives a wait. Marks that never clear are planned again in every submission, so
  SameBuffer (a reader of one pair is the writer of another) and TitleWrote get likelier. More waits act as a part gate
  and would fake a clean picture.
  Change: plan gap pieces in a second pass, one `card_refs` call and one `title_wrote_in` per piece; any refusal, stale
  answer or buffer clash drops that piece to the hold, counted by reason; a gap piece never returns Err.
- **C3. R2 as written leaves title bytes on held marks (I2 false).** "The taken set is cut" in `resend_ahead` and "R2
  does not touch `update_free`": `update_around` runs `update_free` over the whole range outside `busy`
  (B\shadow.rs:5811-5830). Unwatched memory is copied whole (:5937-5943); watched memory is copied wherever a page was
  written, and every landing of the writer's older flights writes those pages. The design's own reproducer uses
  unwatched memory and would fail at value 1.
  Change: put the hold in `held_in_with` so it lands in `busy` (cuts `update_free` and the resend together), for both
  memory kinds; drop the `on_card` early return under value 1. This is not RESEND_SPLIT: only marked bytes are cut
  (about 70 KB), not the declared set.
- **C4. Marks never clear at throttle 0.** R2 + I3 hold a mark while any unlanded flight declares it; a range declared
  every frame with lists always in the air is held for ever (the design's own objection to B). Today's code clears on
  purpose (test `a_window_keeps_the_writers_bytes_until_its_copy_is_done`, :7128-7175: "must clear although the writer
  is declared again"). Effects: every refresh that meets a mark loses the `nothing_new` short cut in every submission
  (:5845, :5876); R3 copies per submission, not per frame; a prelude call in most submissions; a title CPU store
  inside a held range reaches the reader only through the writer's buffer.
  Change: R3 copies again only marks under a flight numbered at or above the mark's own number (under older flights
  only, the bytes are already there: hold, no copy). Frame line adds marks alive, marked KB, preludes and copies per
  frame, refreshes kept off the short cut by a mark. Stop rule: marked KB still growing after 10 frame lines.
- **C5. R3 sees only front boxes.** Ranges also reach `Shadow::update` from `Batch::add`'s joined pending refreshes
  (B\host.rs:13801-13812, flushed :14162-14255), `flush_one` and `refresh_ahead` (:14059). Marks there are held by C3,
  never served. Change: count them apart ("held, box not planned"); no new mechanism unless the count is above 0.
- **C6. Held is not the contract.** A held mark keeps the writer's bytes of an older serve; one mesh with served and
  held parts mixes two frames, which is a stretch shape itself. The 500-interleaving invariant as worded ("zero reader
  bytes older than an unlanded flight") fails for held marks. Change: the model asserts I1 (no title bytes under an
  unlanded declaring flight) and "served = writer at that queue point"; held is counted with its age. Eye verdict is
  valid only if held KB is near 0 and "waited for the writers" did not rise against the count phase.
- **C7. Value 1 equals judged mode 2 for the reader's bytes, by reading.** With a plan, mode 2 closes the gap (box
  plan, :5723-5762), the window store (`PLANNED_AHEAD`, :5348; B\shadow.rs:5338-5341) and later flights for all of the
  planned box (`card_refs` cuts to `by_copy`, which holds every flight in the air). "H-later in mode 2's hold" is open
  only for C5's boxes. Mode 2 stretched twice (28 Nov cap 512, run 155159 cap 64); mode 0 + waits, with no marks at
  all, stretched in 155159 and 163349. Prediction: value 1 stretches unless mode 2 leaves a counted hole.
  Change, phase order in the one stacked launch (shop front, cap 256, throttle 0):
  1. count, mode 1, 30 s. c = 0 and "copied again, window" = 0: STOP-RUN, route is a counter artefact.
  2. count, mode 2, 20 s (counters only). c = 0, window = 0 and "held, box not planned" = 0: value 1 has nothing that
     mode 2 lacks: STOP-RUN, no eye phase, record "judged-equivalent".
  3. only then value 1, 30 s, user's eye, with the validity rule of C6.
  Also read existing L for 20 s in mode 0 + `refresh_waits_writers 1` (counter only): L about 0 there, in a setup
  judged stretching, would retire the whole "given before landing" class.

**Smaller points.**
- R1: the plan is made at :10879, before the submission has its number (:10907) and before S (:11003). Fine because
  flights only leave, but write it down: R3 decides from the plan's `by`, R2 from S, R4 covers the difference. S can
  reuse the `by_copy` clone of `count_under_others` when `line_moves` is unchanged; refreshes run on several threads
  (`wide_each_from`), so S is shared read-only, not a mutex per mark.
- Declared about 100x wider than landed: R3 copies only the marked piece; bytes the writer's shaders did not store are
  right only while the writer's buffer equals title memory, which `title_wrote_in` guards per piece after C2. The hold's
  breadth is the declared set (C4).
- Other views: marks are per reader copy and title address. A second copy over the same bytes has no mark and goes
  through its own steps. Two declaring copies for a byte (the whole-heap copy plus an inner buffer) give TwoCopies:
  hold under C2, counted, never served.
- Not PICKED_WRITES, not CARD_ALL, not block_gate. The hold-only rest (cap, refused, C5) is the RESEND_SPLIT shape
  for those bytes; the reason counters must show it stays near 0.
- Control: `resend_owner` live in `perf::ALL` (0 | count | 1) as designed; make the cap (256 ranges / 1 MiB) a live
  value too, and keep the frame line's wording fixed so the control port and `get_stats` can parse it.

## Implementation

Built 2026-11-30 15:30-16:05 PC clock. Branch `exp/max-resendfix`, worktree `W\build-max-resendfix`, from
exp/max-stretchroute 0914575fb. Tip **a8d8cdf99** (one commit, not pushed). No game was run: everything below is from
tests and reading; cost and picture are not measured.

Contract (kit 10.0.26100.9661, own words, as above): one copy of each byte; N+1's read of X with no CPU store between
sees what N's shaders stored (the title's earlier bytes where they stored nothing); what orders them is the queue's
FIFO plus the title's own barriers and fences, across queues only fences, never the CPU clock. For a host copy: the
writer's bytes at the reader's place on the queue, or title bytes once every flight that declares them has landed.

### What was built (the refute's verdict: BUILD WITH CHANGES; C1-C7 taken)

- **Switch**: live `resend_owner` / `VICTORY_RESEND_OWNER` = `0 | count | 1`, default 0. In `perf::ALL` (75 switches) and
  the menu's list, so `list_switches` / `set_switch` see it. The cap is live too: `resend_owner_ranges`
  (256; 0, 64, 1024, 4096) and `resend_owner_kb` (1024; 64, 256, 4096, 16384). `resend_owner_ranges 0` = the hold alone.
- **New module** `crates\victory-gpu\src\host\resend_owner.rs`; hooks in `shadow.rs` (`held_in`, `resend_ahead`,
  `nothing_new`), `host.rs` (one call in `submit`, the guard's condition, the frame line), `modmenu.rs` (get_stats).
- **R1 snapshot**: `Host::owner_pass`, once a submission at the place of `fence_before_refreshes` (after every wait and
  the asking, before `refresh_front`): clone of `line.by_copy`, the flights' numbers and joined ranges (only flights no
  older than the oldest mark, only at value 1), `LANDING_FLOOR`. Plain lock, never a try-lock. Shared read-only
  (`Arc`). A refresh outside a pass looks itself (counted: "looks outside a pass"). Without the relay, while something
  is being landed every byte counts as declared.
- **R2 + C3 (the hold)**: at value 1 `Shadow::held_in` goes to `held_owned`: every part of a mark that another copy's
  flight in the air or being landed declares (texels too) goes into `busy`, so `update_free` and `resend_ahead` both
  leave it; window and card-memory copy alike; the mark stays. A window's mark whose own copy is not done (fence below
  its value) is held whole as before. Where nothing declares it the title owns it: resent whole, mark gone, as before.
- **R3 + C1 + C2 + C4 (served from the writer)**: the pass does not go through `found` / `plan_from_writers`. Per marked
  copy it takes the range from the first to the last byte the submission's steps refresh of it, lists its marks there,
  and for each part under an unlanded writer that the steps' plan does not copy already:
  only parts a flight numbered at or above the mark's own number declares are copied again (a flight being landed that
  may be that new counts for all); under older flights only, the bytes are the writer's already (held, no copy).
  Each piece by itself: `card_refs` over the piece alone, all of it or none, `refreshed_refused`, writer found,
  no buffer both read and written against the steps' plan and the pieces so far, `title_wrote_in` per writer piece.
  Any refusal = that piece is only held, counted by reason (`NotOnCard` names; TwoCopies and texels land here). Never
  `Err`, never a wait. Pieces join the steps' plan or get a prelude list of their own; `record_from_writers` copies and
  marks them with this submission's number as it does the steps'. Only while `refresh_from_writers` is on.
- **R4**: `PlannedAheadGuard` is armed at value 1 in mode 1 too, and `held_owned` honours it for both kinds of memory:
  what the submission copies from a writer (steps and gaps) gets no title bytes from its refreshes.
- **C5**: the range looked at is wider than the front box (all the copy's steps of the submission), so the joined
  refreshes of steps are inside it. A held part outside any looked-at range is counted apart ("box not planned").
- **Counter L**: a resend into a card-memory copy is served when a served entry of the same reader and the same
  submission from the landing copy lies over it (`stretchroute.rs`, `RESEND if by == 1`). By overlap, as for refresh.
- **Frame line** (target `victory_gpu::host`, values count and 1; wording fixed):
  `resend owner per frame (VICTORY_RESEND_OWNER=v): M marks met; resent, the title owns them A (KB); under an unlanded
  writer: copied again by this submission B (card / window, KB), not copied again C (card / window, KB; in a gap, no
  plan); held H (KB: already the writer's bytes, box not planned, over the cap, refused <reasons>); served in gaps KB in
  N copies; over the cap; oldest held (submissions); snapshot us in P passes, looks outside a pass; step refreshes
  under an unlanded writer neither planned nor waited (KB); marks alive, KB marked; preludes (for gaps alone) with
  copies; refreshes kept off the short cut by a mark; most: #reader under #writer (KB)`.
- **get_stats**: `resend_owner_marks_met, _title_owned_kb, _again_card, _again_window, _not_again_card,
  _not_again_window, _not_again_kb, _held, _held_kb, _gap_kb, _steps_under_kb, _marks_alive, _marked_kb, _pass_us`
  (the last line's numbers a frame; zeros at 0).
- **Value 0**: one switch read in `held_in`, in `resend_ahead` (only for a copy with marks), in `owner_pass` and for the
  guard; same bytes, marks and lists (test below).

### Not built, or built otherwise (say so)

- No reuse of `count_under_others`' clone: the pass clones `by_copy` itself (it needs the line after the waits).
- "A plan that finds `by_copy` empty during a settle's landing becomes a wait": not built (no new wait, C2).
- `rf` is computed only when the count found steps under others, nothing was waited for and there is no plan; with a
  plan it is 0 by construction (`plan_from_writers` serves every such step or refuses the whole plan).
- Counter L's oldest-flight rule per landing batch: unchanged.
- `marked_gaps_are_planned_from_their_writer` tests the pass's core (`gaps`) in the new module, not `Host::owner_pass`:
  no test drives the pass with a device and a line. The prelude path with gap pieces is covered by reading only.
- Box gaps WITHOUT a mark under an unlanded writer still get title bytes from the box refresh (mode 2 plans those; this
  does not). Not counted by L either (L notes step ranges). This is the one reader-byte difference left to mode 2.

### Tests (5080 PC, no game; release test build; through `tools\lock`; `-j 8`; one thread)

- New, 8: module `host::resend_owner::tests` 4 (`marked_gaps_are_planned_from_their_writer`,
  `under_is_what_others_declare_and_newer_what_flights_from_the_mark_on_do`, `ranges_are_cut_and_taken_out_in_order`,
  `every_reason_has_its_counter`); `shadow::resend_owner_tests` 4:
  - `a_mark_under_a_later_flight_is_not_resent_from_title_memory` (window and card copy; mark X done 10 number 42, flight
    43 of another copy declares X, fence 20, refresh with X as a gap). **Fails on the old path**: run with
    `VICTORY_TEST_RESEND_OWNER=0` -> "card false: the reader was given title bytes from before a flight that is ahead of
    it on the queue: 0x11". Passes at 1: X keeps the writer's bytes and the mark; after the landing X is resent whole.
  - `switched_off_nothing_changes`: 0 = old bytes and marks; count = byte for byte the same as 0.
  - `what_the_submission_copies_from_a_writer_gets_no_title_bytes` (R4, both kinds; window's undone copy held whole).
  - `no_title_bytes_reach_a_mark_under_an_unlanded_flight`: 500 seeded interleavings (flights sent and landed, title
    stores, reader submissions) against a one-memory model, window and card copy in turn. Value 1: 1,059,577 marked
    bytes under unlanded flights met, **0 given title bytes, 0 stale**, served = the writer's byte at that queue place.
    Hold alone (cap 0): 0 given title bytes, 134,020 stale (held is counted, not the contract: C6). Value 0: 161,333 of
    720,232 given title bytes. count = 0's bytes exactly.
- One thread batch (`resend_owner stretchroute perf:: modmenu shadow:: land:: watch:: host::late_tests throttle::`,
  `--skip lock`): **261 passed, 0 failed, 2 ignored** (the two were ignored before). In it: shadow 83, watch 72,
  modmenu 44, late_tests 21, throttle 16, stretchroute 9 (served test extended for the L correction), land 7, perf 5
  (registry incl. the three switches; `perf_switches_match_their_module` in modmenu).
- Tests with "lock" in their name, each alone with `--exact`: **40 / 40**.

### Build

- LEAN `cargo build --locked --release -j 8 -p victory`, own target dir (seeded from batch9d's release artifacts,
  deleted after the copy).
- `W\freezerun-20261129-213123\Mangrove-0.3.0-dev.1\play-coolfox\victory-resendfix.exe` (+pdb), 13,836,288 bytes,
  SHA256 **60EA9931581C8E477038BDD77B6E3BEAFDABABFD62B4E76546EF6E6D2B2437F9**.
- `Play-max-resendfix.cmd` there: Play-max-stretchroute.cmd (CRLF kept) with run tag `max-resendfix`,
  `VICTORY_RESEND_OWNER=0`, `VICTORY_RESEND_OWNER_RANGES=256`, `VICTORY_RESEND_OWNER_KB=1024`,
  `EXE=victory-resendfix.exe`; unchanged: `STRETCH_ROUTE=1`, `THROTTLE_PROBE=0`, `OWN_CPUS=auto`, `FRAMEGEN=0`,
  `REFRESH_FROM_WRITERS=1`, `FRAME_THROTTLE=0`.
- This exe is stretchroute + this commit only. It has no `unified_back` (WORKBOARD 15:54 / 16:01: no stretch seen at cap
  256 with unified_back 1 + keep_stores 0). If that verdict holds, stack a8d8cdf99 into the batch that has it and judge
  there, or park this route.

### Judge plan (one launch, all flips live through `set_switch`; shop front with close NPCs, cap 256, throttle 0)

Read per phase: the "resend owner per frame" line (or get_stats `resend_owner_*`), "stretch route L" by route, ms/frame,
and "waited for the writers" on the from-writers line.
1. `resend_owner count`, mode 1, 30 s. If "not copied again" C = 0 and "copied again ... window" = 0: the resend route is
   a counter artefact -> STOP-RUN, no eye verdict.
2. `resend_owner count` + `refresh_from_writers 2`, 20 s, counters only. If C = 0 and window = 0 there: value 1 has
   nothing mode 2 lacks -> STOP-RUN, record "judged-equivalent" (mode 2 stretched twice). Back to mode 1.
3. Only then ABAB: `resend_owner 0 / 1 / 0 / 1`, 30 s each, throttle 0. At 1 read: C = 0 and window = 0 (by
   construction; anything else is a bug); L resend from 199-322 runs to under 5; held KB near 0 with its reasons; "served
   in gaps"; snapshot us a frame (bar: under 300 us a frame over the count phase); "waited for the writers" must not
   rise (0.12 waits, 0.30 ms today); ms/frame against the 0 phases.
4. Stop rules: "KB marked" still growing after 10 frame lines at 1 -> back to 0, STOP-RUN. Held KB not near 0 or waits
   up -> the eye verdict is not valid (C6); try `resend_owner_ranges 1024` once, else stop.
5. If 3 holds: the user's eye in the two 1 phases (NPC meshes at the shop front), then `resend_owner_ranges 0` for 20 s
   (the hold alone: tells served from held).
6. Counter only, 20 s: `refresh_from_writers 0` + `refresh_waits_writers 1`, read L. L about 0 there (a setup judged
   stretching) retires the whole "given before landing" class.
