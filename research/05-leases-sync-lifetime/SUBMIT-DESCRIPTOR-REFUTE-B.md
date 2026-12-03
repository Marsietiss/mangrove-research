# SUBMIT-DESCRIPTOR-REFUTE-B: cost, evidence, double count

Independent refute, lens B (cost / evidence / double count / can-it-fail-safely).
Documents only: no build, no run, no exe, no push, no subagents.

Target: `W\SUBMIT-DESCRIPTOR-DESIGN-1.md` (design sub-agent, 2026-12-02).
Context used: `VICTORYHOPE-LEVERS-1.md`, `DIAGRAM-TASKZERO-1.md`,
`RING-POOL-HOST-REFUTE-B.md` (the double-count trap), `DESC-SITES-REFUTE-B.md`,
`SETTLE-10MS-1.md`, `SETTLE-WAIT-REFUTE-B.md`, the WORKBOARD tail.

Sources, in the order the standing rules ask:
- graphify-notes first (topic query: descriptor pack/prune, submit wait, heap ticket, relay,
  behind lane). It surfaced the prior desk findings that bound this design and WORKBOARD:468,
  which records the same lane fact this refute measures independently.
- graphify-code at `docs/graph/src-current` (21,246 nodes) for `preparing_put_at`,
  `Recording`, `Behind`. That graph is a snapshot of another tree, so every line below was
  then read in `build-ringbook` head `71b06a266` (the worktree has uncommitted pool-census
  edits in `placepool.rs`, `xmem.rs`, `lib.rs`; the lines cited were checked where cited and
  may move by a few in the dirty files).
- The kit graph was not walked: no console guarantee changes here. The question is host-side
  cost and which switches the arm runs; the contract ids used are already kit-cited in
  `docs/contracts/`. No kit text is reproduced.
- Exa not used: internal port map, no external facts needed.

Runs read: `rel045-dev2-check/substrate/bvh-runs/20261202-180920`, `-181819` (ring off,
the 42.4 ms arm), `-182125` (ring all), `-190231` (count launch), `-191042`; each `env.txt`;
logs ANSI-stripped. The ring-off logs do not carry the descriptor, thin, relay or lane lines
(their log filter omits those modules), so the only measured numbers for those mechanisms
are from `-190231`. The design is right not to mix the arms; this refute keeps the split.

Labels: CODE, MEASURED, THEIRS, GUESS, ESTIMATE; H_Lim / I_Lim / U_Lim.

---

## Verdict

**BUILD-WITH-CHANGES. Scope: STAGE 0 (COUNT) ONLY, and only after P0-1 and P0-2 are
answered in the text. Stages 1 to 4 stay gated (I_Lim / U_Lim, not impossibilities).**

Why not as written: two P0s change what the count must measure and what the arm already
contains. As written, stage 0 can report a false zero or a false positive on the exact
question it exists to answer, and stage 4 is planned around a substrate gate that is not
there.

Why not DO-NOT-BUILD: the count is cheap, read-only in the title's eyes, and the questions
(is any descriptor CPU on the critical path, does prune/pack relieve it, is the map residual
real) are the right next questions. The design is also correct that the coalesce, table_same
and render-target-reserve rows are already banked, and it correctly refuses to carry donor ms.

The design's honest range (1-6 ms, not the donor headline) is directionally right but its
lever-1 attribution is in the wrong bucket; see P1-1.

---

## P0 findings

### P0-1 (evidence; double count in the wrong direction): the measured arm runs the relay and the async submit lane

CODE:
- `crates/victory-gpu/src/shadow.rs:2697-2709`: `relay()` is ON when `VICTORY_RELAY` is
  unset (the default; only `VICTORY_KEEP_SNAPSHOTS=1` turns it off).
- `crates/victory-gpu/src/host.rs:4092-4105`: `late_stage()` is 3 when `VICTORY_LATE_WAIT`
  is unset and `relay()` is true.
- `crates/victory-gpu/src/host.rs:4146`: `late_free_present()` is `late_stage() > 2`, so true.
- `crates/victory-gpu/src/queue/behind.rs:1036-1044`: the lane is on when
  `(VICTORY_ASYNC_SUBMIT==1 || thin::wanted()) && started()`; `thin::wanted()` is
  `VICTORY_THIN=1`.
- `crates/victory-gpu/src/queue/behind.rs:1057-1061`: `started()` is
  `late_free_present() && cuts()`; `cuts()` defaults on (`queue.rs:111-114`).
- `crates/victory-gpu/src/queue/behind.rs:495`: the lane thread calls
  `preparing_put_at(stamp)` around each submission it prepares.

ENV, all five arm runs: `VICTORY_THIN=1`, `VICTORY_THIN_THREADS=8`,
`VICTORY_RELAY_COPY=1`, `VICTORY_FETCH_CHECK=1`; no `VICTORY_RELAY`, no
`VICTORY_LATE_WAIT`, no `VICTORY_ASYNC_SUBMIT`.

MEASURED, `-190231/victory.log`: "submissions are prepared and sent by a thread of ours, not
by the thread that submits (VICTORY_ASYNC_SUBMIT=1)"; per frame "35.0 in 1.0 presents,
16.4 in the line when one was added (at most 40); that thread worked 39.3 ms; threads of the
title waited 0.0 ms for room in the line, 19.2 ms at presents"; "the relay per frame
(VICTORY_RELAY=1): 19.8 flights landed ... that thread waited 20.3 ms for the card ... and
2.0 ms for fetches of card copies' pieces". WORKBOARD:468 records the same fact
("VICTORY_THIN=1 + RELAY=2 -> behind lane on, presents sent ahead").

Consequences, each a change in the text:
1. Section 2.3 and section 6 call the heap-ticket "inert without the behind lane" and ask the
   A/B arm to "also carry the relay/async substrate (VICTORY_RELAY=1, cuts, THIN)". The arm
   already carries it. `PUT_AT` is set by the lane (`behind.rs:495`), so
   `VICTORY_HEAP_TICKET=1` is a free live phase in the arm, not a gated design, and the
   "substrate is a separate decision with its own cost" framing is wrong for this arm.
2. The prescribed value is a hazard. Setting `VICTORY_RELAY=1` selects relay stage 1
   (`host.rs:4193-4205`: stage 2 unless `VICTORY_RELAY=1`), i.e. "both wait for everything".
   Following section 6 verbatim would change the arm and perturb the A/B. Do not set
   `VICTORY_RELAY` at all.
3. Row 6 (FETCH_ON_CARD): "relay is OFF in the arm" is wrong, so the overlap is larger than
   stated. The relay already fetches card-copy pieces over the copy queue
   (`RELAY_COPY=1`), measured at 2.0 ms/frame of fetch wait on the landing thread. Count what
   remains (in-submission fetch under `CARD_STEPS=2`) before any build.
4. Row 3's ceiling stands at ~0.63 ms but its gating does not: the donor's line wait goes
   1.66 -> 0.59 with the ticket, while our OFF state already reads 0.63 (190231 descriptor
   line). The headroom is at most ~0.6 ms, likely less.

Deciding measurement: `TICKETS[0]/[1]` in a phase with `VICTORY_HEAP_TICKET=1` while the
lane runs (it does), plus the descriptor line's "waited for" ms in the same phase. If
`TICKETS[0]` is 0 with the lane on, the lever is inert for a different reason (PUT_AT
coverage or no covering round) and the count must say which.

Smallest fix: correct section 1 rows 3 and 6, section 2.3's gate paragraph and section 6's
relay bullets; delete `VICTORY_RELAY=1` everywhere; make heap-ticket a free live phase read
through TICKETS plus its waited ms. Label: I_Lim (plan), MEASURED evidence.

### P0-2 (evidence): stage 0's deciding counter is on the wrong thread; there is no title-thread "table-wait" in this arm

CODE:
- `crates/victory-gpu/src/queue.rs:588-591`: with the lane on, Execute pushes the recordings
  (`behind::submit`) and returns. The title's thread does not translate and does not wait
  for tables.
- `crates/victory-gpu/src/queue/behind.rs:703-707, 730-732, 755-759`: the lane's job for a
  submission is met only when every `Recording` is done, and `settle()` calls
  `Recording::wait()`. The lane waits for translation; the title does not.
- `crates/victory-gpu/src/draw.rs:4924-4975` (`table_entry`): table records are made on the
  translating threads.

MEASURED, `-190231`: "list calls translated by threads of ours per frame (VICTORY_THIN):
42,337 in 123.9 ms (all threads), 213.6 lists, 339.9 pieces; left in the middle 0.00". The
lane "worked 39.3-40.4 ms" in a 39.7 ms frame; the title waited "0.0 ms for room, 18.4-19.4
ms at presents"; the frame line: 21.9 preparing, 10.3 on the GPU, 5537 draws.

So the design's counter ("submit-thread table-wait ... hook at the bind/table-done wait,
`draw.rs` bind path near 4934 and `list.rs tables_done`") measures either translation-thread
time (inside `table_entry`) or the lane's settle on recordings. It cannot read a title-side
wait, because there is none. It can report ~0 while a real lane wait exists, or a non-zero
that is not a frame wait. That is the same class as SETTLE-WAIT-REFUTE-B P0: a thread total
is not a frame prize, and a zero without the right control proves nothing.

Deciding measurement, which stage 0 must produce instead:
(a) translation ms per kind: table entry/make vs everything else, and per-thread max and mean
    in the 8-thread pool (190231 gives only the sum, 123.9 ms);
(b) the lane thread: its 38-40 ms of wall work split into CPU vs driver-blocked, and its wait
    on `Ask::Lists` (`Recording::wait`) per frame;
(c) the title's waits: room and presents (already printed);
(d) Coz causal frame-ms for the table/descriptor region, on vs off, not the region duration.
Go rule: build prune/pack only if (a) shows table make as a material share of the pool AND
(b) or (c) moves with it, or (d) shows a causal delta of at least the noise floor.

Smallest fix: replace stage 0's counter list and hooks with (a) to (d); delete the
"table-wait at the bind path" as the deciding number. Label: I_Lim (measurement design),
U_Lim on the prize until counted.

---

## P1 findings

### P1-1 (evidence): "0-4 ms of the non-copy prepare" is in the wrong bucket and is not grounded

The ~13 ms non-copy prepare is the title's prepare (frame line 21.9 preparing in 190231,
23.0-24.7 in the ring-off arm, including copies 10.4-11.4). Table making is not in that
bucket: it is in the translation pool (123.9 ms all threads) and, at send time, the lane.
So the prize, if any, is frame ms from relieving the pool or the lane, not a share of the
title's 13 ms non-copy prepare.

The measured pool average is ~15.5 ms per thread (123.9 / 8), while the lane is the
near-saturated thread (38-40 ms of a 39.7 ms frame). If the pool is not the limiter, the
prune can be 0 frame ms even though it cuts real CPU. That is the honest shape of the
estimate: 0-4 ms is an upper bound on a mechanism that may be off the critical path, pending
(a) to (d) in P0-2. Smallest fix: rewrite section 1 row 1 and section 5.1's lever 1 bullet
in those terms. Label: U_Lim.

### P1-2 (evidence): PACK's premise (the 64-dword root cap) is undemonstrated

The pack exists donor-side to stay under the root-signature cap. Our root signature emits one
parameter per distinct (slot, kind) root view plus one user-data block per stage
(`crates/victory-shader/src/emit/host.rs:176-220`). Neither the design nor the logs show a
bind that hits the cap. If cap-exceeding binds are ~0 in the arm, `BUFFERS_AT=2` has no
purpose beyond fewer table records, which is the prune's territory (and the pack adds an
upload block and a shader resolve, per section 7). Stage 0 must count binds that would
exceed the cap, buffer-view slots per draw, and their share of table-make ms. Go rule: pack
only if cap binds > 0, or buffer-view make ms is a material share and the prune cannot reach
it. Smallest fix: add those counters. Label: U_Lim.

### P1-3 (can-fail): prune eligibility is narrower than the design implies

The read set is static for plain slots, but views picked by computed index
(`heap_buffer_pass`, `draw.rs:1405`; textures picked by index) are where big tables live,
and their read set cannot be proven statically. The design's fallback ("emit the full table
when the read set is unproven") is right, but it can make the prune a no-op exactly where it
matters. Stage 0 must count prune-eligible binds (read set provable) separately from
pack-eligible. Also note an existing partial mechanism: `VICTORY_SKIP_UNREAD_TWINS`
(`crates/victory-gpu/src/descriptor/host.rs:4644-4663`, launch only, off in the arm) already
drops the raw twin of unread list views. Enabling it is a cheaper first experiment than a new
prune, and if it is left off it should at least be named as a confounder. Smallest fix: add
the eligibility counter and a line on SKIP_UNREAD_TWINS. Label: U_Lim / I_Lim.

### P1-4 (can-fail): stage 0 is not count-only if it "enables the existing TICKETS line"

`TICKETS` is incremented only when `heap_ticket()` is true
(`crates/victory-gpu/src/descriptor.rs:317-336`), and the line prints only then
(`descriptor.rs:753-760`). Enabling it turns the safe form of the round-cover on, which is a
behaviour change and is exactly the lever being measured. Either add a would-have-covered
counter under a count switch with `heap_ticket` off, or move the TICKETS reading into stage
4's own live phase. As written, stage 0 mixes a behaviour change into the arm that is
supposed to change nothing. Smallest fix: split it; named test: the count arm's frame line
must show `VICTORY_HEAP_TICKET` unset while the count still reports would-cover. Label:
I_Lim.

### P1-5 (can-fail): the pack changes emitted DXIL, so the warm pipeline cache must key on it

The fingerprint is over `shader_cache::translation()`, which hashes a fixed switch list plus
`emit::host_settings()` (`crates/victory-shader/src/emit/lower.rs:1716`, four values: widest
wave, view-heap limit, raw views, host hardware choice), and the key is used by
`pipeline/known.rs:227-234`. A new pack setting must be added to that list or to
`host_settings()`, or an off-run can be served the on-shaders from `cache-0.4.5`, and the
A/B's first on-phase can reuse off-cached DXIL. Must-fail: warm cache, run off then on; the
shader must be re-emitted and its parameter form must differ (assert the emitted bytes or
the root-parameter kind, not a valid index). Smallest fix: add the pack switch to the key and
the must-fail. Label: I_Lim (correctness of the experiment).

### P1-6 (evidence): lever 2's residual is smaller than 0-1.3 ms and its thread is named wrong

`VICTORY_MAP_DECOUPLE=3` is already in the arm (env). It already (a) takes the views lock one
range at a time so the title's own mapping calls go between ranges, (b) raises urgent guard
takes, (c) splits the guard lock for single-view faults and counts what still changes
protections under it (`crates/victory-gpu/src/watch.rs:3495-3560`; `xmem.rs:1990`
`let_the_waiters_in`). The batch runs on the title's `CopyPageMappings` caller thread
(`crates/victory-gpu/src/queue.rs:1312-1360`), not the submit lane. So the donor's "submit
thread -1.28 ms" has no direct counterpart; the residual is the batch's own ms on that title
thread plus eviction, whose location the design itself says is unconfirmed. Stage 0 must
count the batch's ms on the calling thread, not "mapping-job ms on the submit thread". Treat
0-1.3 ms as an upper bound, likely under the noise floor. Label: U_Lim.

### P1-7 (evidence): the heap-ticket is worth a free phase, not a build stage

With the lane on (P0-1), `VICTORY_HEAP_TICKET=1` costs one env var and the existing counter.
But the ceiling is 0.63 ms measured with the ticket OFF, which is already about the donor's
ON figure (0.59), and the noise floor is 0.4-1.2 ms. So one A/B pair cannot resolve it. Take
TICKETS plus the waited ms, and do not spend a stage on it. Do not relax the `take_now`
guard (`descriptor.rs:350-363`, the CC1/CC2 stale-record class); the design is right about
that and it is the best part of section 2.3. Label: I_Lim (cost/benefit).

### P1-8 (priority): the settle lane is the largest wait, but its causal value is unproven

The design correctly excludes the ~10 ms settle wait and puts it in the settle lane. It then
calls it "the single largest OUR-config CPU lever found today" (section 5.1). SETTLE-WAIT-
REFUTE-B P0 recorded that the UB=1 arm (no writer wait) ran at 43.1-43.7 ms, not faster, and
that no log line shows the title blocking on the submit thread. So: largest wait, yes;
largest lever, not shown. The right move is the already-built `SETTLE_COUNT` run plus Coz, in
the same launch as the descriptor count if the branches can be merged. Do not reorder the
descriptor work on this assumption in either direction. Deciding measurement: Coz causal
frame-ms for the refresh wait, UB=0. Label: U_Lim.

---

## P2 findings

- P2-1: the contract-copy warning is wrong today. `build-ringbook/docs/contracts/zero-copy.md`
  is byte-identical to `build-zc-public` (same md5), titled PB-1..22, with no "IMPOSSIBILITY"
  wording. Either the author read it at an older commit or confused it with another copy.
  Citing the public copy is still the safe rule; correct the stated reason.
- P2-2: section 1 row 4 lists `tabled_keep` as banked. It defaults off
  (`perf.rs:855-857`) and is unset in the arm. `fresh_tables` and `table_same` are banked;
  `tabled_keep` is not. Decide whether enabling it is a cheap test or a known risk.
- P2-3: `draw.rs:1255` ("ms from the table, ms by slot") is a unit-test micro-benchmark, not
  a runtime counter, and the 14.4 us/draw figure from PROJECT.md is not measured in this
  arm. Do not list it among counters already present.
- P2-4: the design lists `relay_copy` as "default 0" but does not note that the arm sets it
  to 1; with the relay on it is live. `VICTORY_FETCH_CHECK=1` is the guard for the
  relay-stage-2 + `CARD_STEPS=2` combination; do not change it in an A/B arm.
- P2-5: five phases (all-off, prune, pack, map, heap) in one launch, interleaved ABAB, in
  5-10 minutes: define samples per phase and void rules, and keep the count overhead present
  in both arms. The heap phase cannot resolve 0.6 ms; give it Coz or a longer pair, or accept
  UNRESOLVED.
- P2-6: "ONE shop A/B" cannot decide the pack on the GPU-bound 1440p RT profile, which the
  design itself requires. That is a second config and a second launch. Put it in the plan,
  not only in section 7.
- P2-7: the stage plan contradicts itself. Section 4 builds stages 1-4 only if stage 0
  answers; section 5.2 merges stages 0-4 into one exe before that answer. Choose: (i) a
  stage-0 exe, one shop count, then build, then a second exe and A/B (two launches), or
  (ii) build stages 1-4 speculatively behind switches and accept the build cost.
- P2-8: a new eviction thread (lever 2) must be created only when `VICTORY_MAP_CHEAP` is on,
  or the off arm is not byte-identical in resource use even though its output path is.

---

## Answers to the six questions

**1. The banked table, checked against the arm's env and the code.**

| Donor lever | Our mechanism | Present | In the arm | Evidence |
|---|---|---|---|---|
| BUFFERS_AT=2 (pack) | none | no | - | 0 files for the switch |
| TABLE_RECORDS=1 (prune) | `fresh_tables` memo + `table_same` (dedupe, not prune) | partial | memo always, `TABLE_SAME=1` | `draw.rs:815-816`; env |
| KNOWN_ALL | `table_same`, memo, `tabled_keep` | partial | table_same on, tabled_keep off | `perf.rs:842-849, 855-857`; env |
| LIST_KEEPS | `tabled_keep`, `DynamicBits` | code present | off | `perf.rs:855-857`; env |
| ROOT_KEPT | `root_srv_slots` per list | code present | n/a | `draw.rs:829` |
| HEAP_ROUNDS_COVER | `VICTORY_HEAP_TICKET` | yes | OFF, and NOT inert | `descriptor.rs:365`; `behind.rs:495,1044`; 190231 log |
| MAP_CHEAP | `PAGE_MAP_COALESCE` + `MAP_DECOUPLE=3` | yes | on (default), 3 | `xmem.rs:1925-1927`; env |
| MAP_RUNS/UNMAP_LATER | run-based map + `view_matches` reuse | yes | on | `xmem.rs:1940-1980` |
| READ_AHEAD | `host/ahead.rs` absent | no | - | only `texture/ahead.rs` |
| FETCH_ON_CARD | `relay_copy=1` + relay stage 2 | partial | ON | env; `host.rs:4193-4219`; 190231 log |
| RT reserve 1792 | 1536 | yes | on | env; `release_defaults.rs:225` |

Conclusion: the design's claim that pack/prune is the only un-banked potentially-large lever
is confirmed for size. The corrections go both ways: more is already on than the design
accepts (relay, fetch lane), and one existing switch is wrongly called inert (heap ticket).
No new double count of coalesce, table_same or the reserve was found. `tabled_keep` is the
one item wrongly called banked.

**2. Is 0-4 ms honest?**
As an upper bound on a mechanism that may be off the critical path, yes; as "of the non-copy
prepare", no (P1-1). The design must state the prize as frame ms with a Coz causal delta, and
stage 0 must count translation ms per kind and per thread, the lane's wait on recordings, and
the present wait. A single shop A/B at a 0.4-1.2 ms floor cannot decide a 1-2 ms prune; Coz or
a longer pair is required. The donor 32 ms stays removed.

**3. Is the heap-ticket worth enabling, and what substrate is missing?**
The substrate is not missing: the lane runs and sets PUT_AT (P0-1). Enabling it is a free
live phase, but the ceiling is ~0.63 ms with the ticket already off, which is about the
donor's on figure, so it is worth one phase and no build. The map residual (0-1.3 ms) is an
upper bound; `MAP_DECOUPLE=3` already banks part of it and the batch runs on the title's
mapping-call thread (P1-6). Real only if stage 0 shows mapping ms on a critical thread.

**4. Is the ~10 ms settle credited here, and where does it live?**
Not credited: sections 0, 5.1 and 6 all keep it out of this port, which is correct. It lives
in one `relay_wait(WHY_READ)` inside `wait_for_other_writers`
(`crates/victory-gpu/src/host.rs:11416-11440`, under `relay_exact`), reached from
`Host::settle`; measured at 10.3 ms/frame in 190231's drain line, all of it "title memory
read". It is the largest wait found, but its causal frame value is unproven
(SETTLE-WAIT-REFUTE-B P0: the UB=1 arm was not faster). Measure it with the already-built
SETTLE_COUNT plus Coz; do not assume it dominates.

**5. Can it fail safely?**
Mostly yes. Default off is byte-identical for prune, map and heap as designed, and the
refusals fall back to the old path. Four holes: (i) stage 0 is not count-only if it enables
TICKETS (P1-4); (ii) the pack changes emitted DXIL and the pipeline cache key must include it
(P1-5); (iii) a background eviction thread must be created only when the switch is on
(P2-8); (iv) prune eligibility must be counted, or the prune refuses where it matters
(P1-3). The must-fails M1-M15 have real cases with expected-byte assertions (M1, M2, M3, M5,
M6, P1, P2 are sound). M15 needs the lane-on case added: with the lane on, the "count blind
with the lane off" premise cannot be exercised in the arm.

**6. Is the stage plan sound?**
Count first, then prune, then pack only if the wait is real, then map, then heap: the order
is right. Two changes: the go rule must be Coz/thread-attribution based (P0-2), not a
"table-wait"; and the "ONE exe" plan contradicts the build-only-after-count rule and needs
the second 1440p check (P2-6, P2-7).

---

## What I tried and could not break

- The count-first discipline and the refusal to carry donor ms (227->195, 34->8, -1.28,
  13-40->3-5) are right; the 1-6 ms total is labelled an estimate, not measured.
- The double-count rows that are right, verified in the tree and the env: `PAGE_MAP_COALESCE`
  default on (`xmem.rs:1925-1927`) is MAP_RUNS + UNMAP_LATER=keep; `TABLE_SAME=1` in release
  and in the arm; the `fresh_tables` memo (`draw.rs:815-816`); the render-target reserve is
  1536 in the arm (`release_defaults.rs:225`) against the exe default 3072
  (`resource.rs:1858`), so that lever is done.
- The heap-ticket safety guard (`take_now`, `descriptor.rs:350-363`) is correctly identified
  as the CC1/CC2 property; a naive accept-any-round port would reintroduce black faces. This
  is the strongest part of the design and should be kept verbatim.
- The default-off pattern is structurally sound for prune, map and heap. The exceptions are
  listed above (P1-4, P1-5, P2-8).
- The canaries that assert expected material/record bytes rather than a valid index are the
  right controls; the wrong-material lesson is applied correctly.

## Not checked

No build, run, exe, game, push. Exa not used (reported). The kit graph was not walked: no
console guarantee changes here. I did not verify the donor numbers (THEIRS) or whether our
fresh-table count resembles 9,294; stage 0 decides that. I did not measure translation per
thread (190231 has only the sum) or the lane's CPU vs driver split; those are stage-0 items.
All measured mechanism numbers above come from the all-on count-launch exe (190231), not the
ring-off 42.4 ms baseline, whose log filter omits the relevant modules.

## Handback

Note: `W\SUBMIT-DESCRIPTOR-REFUTE-B.md` (this file).
Verdict: BUILD-WITH-CHANGES, stage 0 count only; stages 1-4 gated.
P0-1: the arm runs the relay and the async submit lane (heap-ticket not inert; do not set
VICTORY_RELAY=1; fetch overlap already on).
P0-2: stage 0's deciding counter is on the wrong thread; count translation per kind/thread,
the lane's wait on recordings, the present wait, and Coz.
P1: wrong bucket for 0-4 ms; pack cap premise unshown; prune eligibility; TICKETS is not
count-only; shader cache key; map residual already partly banked by MAP_DECOUPLE=3; heap
ticket free phase not a build; settle largest wait but unproven causal.