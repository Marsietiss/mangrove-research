# TWIN-REVIEW-3: independent review of max/twin-exact3 e5b5b9ab6 (VICTORY_TWIN_SYNC_EXACT=3, OWN-PUB R1-R8) before its first launch

2026-12-07 17:09. Reviewer: Opus, account 2 (not the author). Code review only: nothing built, no game started, nothing in the branch edited. NO CAPTURE: this is a code review, not a perf claim. Labels: KIT / MEASURED / CODE / GUESS.

## VERDICT: RUN WITH CHANGES (the changes are to the run recipe only; no code change is needed before the first launch)
- **P0: 0.** No path found that writes wrong bytes, a wrong range, or at a wrong time into title memory beyond what the Lean model accepts. No lock cycle or synchronous-wait cycle of the =2 v2/v2.1 kind (CODE, sec. S1).
- **P1: 2.**
  - **P1-1 cost (F3).** Every landing reads the twin over every declared byte inside the spans. The =2 runs MEASURED 183-629 MB a frame declared at landings, with "outside the spans 0". The run may therefore be too slow to judge flicker by eye. This is GUESS until the first warm-up prints the cost clause.
  - **P1-2 observer attribution.** "UNHANDED 0" does not show that A1 holds, and "kept as declared" is not purely the fix acting. A card byte nobody declared, sitting inside ANY in-air flight's declaration (including the flight's own: sent-ahead flights are numbered before their own sync), is counted as kept and is later published.
- **P2: 7** (sec. S1).
- **Recipe changes (required):**
  1. A cost gate in the warm-up, before the user's eye is spent (S4).
  2. Read UNHANDED as "outside every in-air declaration, sampled", not as "A1 holds".
  3. Add the stop conditions in S4: book growth, INDIRECT GROWTH, R2 BROKEN, CANARY/OBSERVER, device removed, crash.
  4. Back up the save first: this is the first value that feeds card bytes to the title's CPU in every twinned part, and every earlier EXACT>=1 run crashed or hung (MEASURED 12-06, 7 of 7).
- **Launch target checked:** Play-reflect64.cmd on exe 705e5bafa. heap_twin.rs and xmem.rs are byte-identical between e5b5b9ab6 and the train merge 7750d795e, and between 7750d795e and 705e5bafa (`git diff --stat`: empty). In 705e5bafa host.rs the =3 order is kept (CODE): sync L13368 < `SyncWriter::number` L14009 < ExecuteCommandLists L14033 < `wait_fence` L14081 < `twin_sync.land()` L14177.

## Scope table
| id | status | evidence |
|---|---|---|
| S1 | done | Diff 84fefc132..e5b5b9ab6 read in full apart from the tests (heap_twin.rs non-test hunks, host.rs, xmem.rs); every R1-R8 site checked against ARCH6-LEAN-1 sec. 2. 0 P0, 2 P1, 7 P2, each with a sequence and a smallest fix (below). Hang / deadlock: no cycle (lock graph below). |
| S2 | done | Every counter of the `heap twin OWN-PUB per frame` line is classed (real observer / sampled / identity / NOT EXERCISED in this config) against profile-reflect62 + EXACT=3 (table below). =0 / count / 1 / 2: unchanged by the diff (CODE, hunk by hunk). |
| S3 | done | CONFIRMED from CODE for declared writers, with named uncovered paths: host RT vertex / index / packed / transform / instance-array inputs come from the twin's placed copy. Their refresh is a no-op there, so the twin sync (`send_part_pub` under 3) decides what the build reads. Not covered: A1-undeclared writers; `InstanceSource::Pointers` and the `fill_scratch` fallbacks (title memory at submit); copies that are not placed; GPU-RO bytes. |
| S4 | done | RUN WITH CHANGES (recipe only). F3 cost GUESS 0.1-0.6 s a frame at the shop-class load (I_Lim). Measuring line, watch list and stop conditions are in S4. |

## Sources (per source, as the brief asks)
1. **graphify-code** (MCP).
   - Used: `geometry_copy` neighbours (callers `plan_geometry` build.rs:2323, `instance_pass` build.rs:2518; callee `shadow::existing` build.rs:2310).
   - The =3 symbols (`send_part_pub`, `fill_pub`, `land_pub`, `publish_pub`, `publish_alias`, `SyncWriter`, `cell_part`) are new in this commit and are NOT in the snapshot graph (built before e5b5b9ab6). Their callers and callees were therefore read from the commit itself (`git show e5b5b9ab6:<file>`): heap_twin.rs, host.rs, shadow.rs, hostrt/build.rs, xmem.rs. Every line cited is at e5b5b9ab6 unless marked 705e5bafa.
2. **graphify-notes.** Used for the TWIN-EXACT-2 / TREE-VANISH-3 / ARCH6 neighbourhood (TWIN-EXACT-2 sec. 9-11, TWINS-REVIEW-1, TREE-TWOCOPY-1). Then read: TWIN-EXACT-3, ARCH6-LEAN-1, TWIN-EXACT-2 sec. 0, 9, 10, 11 and TWIN-ALIAS-CONTRACT-1 (MEM-A16 row, U1).
3. **Contracts** (`docs/contracts`, kit 10.0.26100.9661), rows read: LD-A1, MEM-A16, MEM-A29, CP-A25, GX-A10, GX-A12 (with CP-A23, LD-A12).
4. **Exa: not used.** No D3D12 or driver question arose: the fence semantics used are GX-A12 and the code's own `wait_fence`.
5. **Run logs** (MEASURED):
   - 20261206-221132, -224641 and -232116 (=2 hand-back admission and cost);
   - 20261207-154835 (count at the shop: twin 176 MB used, records 44,544 parts = 174 MB, 168.5 declared shader writes a frame, pages mapped into the heap 0, aliases 0).
6. **Kit graph: not queried.** The contract rows carry the kit citations and no title-visible rule beyond them is touched.
7. **Tests: not re-run.** The game was up (user playing), so cargo has 0 lock slots. The author's TEST LINE (96 pass / 2 fail, both failing on base too) is quoted, not verified by me.

## S1: diff review (publication, fence order, aliases, timing switches, hangs)

### What is right (CODE)
- **R2 (records at creation).** `fill_pub` runs in `place` / `place_view` before `t.cover` (heap_twin.rs, diff L29-58). These are the only two `cover` sites outside the tests (L2805, L2896). A placed byte is therefore known from creation. `t.in_place` (VICTORY_TWIN_HOME=title) is not in the profile.
- **R6 / R7 order (relay site).**
  - Relay: the flight fence is waited at host.rs L11619 / L11637, before `relay_land`. `landed` (L11865) runs before "landing: read-backs, telling the title".
  - Settle: `wait_fence` L12689 comes before `landed` L12749, which comes before the tells.
  - Synchronous: Signal, then the event wait, then `wait_fence` while the completed value < submitted (L14081 in 705e5bafa), then `twin_sync.land()` before `card_done` and the bottom-of-pipe writes.
  - `land_pub` runs first inside `landed`, so publication always comes before the tell (GX-A12, LD-A1).
- **R7 byte rule.**
  - `publish_part_checked` stores a byte only where it is known, the twin differs from the record, and title memory equals the record. It stores runs of exactly those bytes (`copy_nonoverlapping` of `[from, k)`, where the loop condition re-tests every byte).
  - GPU read-only pieces (`memclass::pieces`, GPU_RO) are removed before reading (MEM-A29, CP-A23).
  - The range is clipped to `[t.start, t.end)` and the spans.
- **R5.** `send_late` numbers its flight (host.rs L12268) before `submit`. `execute_own_marked` does too (L12507). The synchronous path numbers before Execute (L13977). `send_part_pub` holds the book's read lock across its decision and its twin write, so a flight numbered meanwhile reaches the card only after that write.
- **R3 / R8 send.**
  - Inside an in-air declaration, only title-changed known bytes are sent.
  - Everywhere else the title's bytes are sent whole, which is =0's behaviour for undeclared card bytes (title wins: a one-frame revert, never a lost reset).
  - The record follows exactly what was sent.
- **Lock graph (hang question).** No cycle (CODE):
  - Sync: shard -> `PUB_AIR` read -> (`memclass` on the sampled observer path).
  - `pub_numbered` and the end of `land_pub_on`: `PUB_AIR` write, a leaf.
  - Publication: `ARG_PARTS` (released), then a shard. No book is held while publishing: this is the exact fix for the v2 inversion (book -> shard against shard -> book, run 221132).
  - `ALIASES`: a leaf, taken before shards. `heap_page_shown` drops it before `drop_records`.
  - `place` -> `fill_pub`: `TWIN_PARTS` write -> shard. Nobody takes `TWIN_PARTS` under a shard.
  - Nothing waits for the book to empty: `writers_in_air()` is read only by =2's observer (L4542) and by the lines.
  - So =3 cannot hang like =2 v2 (a lock inversion). A SLOW publication can still hold the title's tells and the submitter's `wait_for_other_writers`: a slow-down, not a deadlock (see P1-1).
- **SyncWriter.**
  - `Drop` forgets an unlanded flight (`pub_forget`). A `fail()` path between number and land leaves no book entry behind.
  - The synchronous flight is numbered AFTER its own sync (host.rs L13336 < L13977), so its own bytes get the conservative whole send.

### Findings
**P1-1 (cost of F3; U_Lim until measured, the fix is I_Lim).**
- Sequence: each landing runs `publish_pub` over the flight's joined declared intervals inside the spans. For every 4 KiB part it does:
  - `memclass::pieces` (a lock and an allocation);
  - a shard lock;
  - a 4 KiB `before` copy of title memory, made even when `check` is false;
  - a write-combined read of the twin over the declared bytes (`read_twin`).
- MEASURED in the =2 runs (same declaration sites; `hands_back()` is true for both values): declared at landings 228-274 MB a frame (221132, 232116) and 467-629 MB a frame (224641), "outside the spans 0".
- =2 read only the non-deferred argument-part bytes (~2-10 MB a frame, "as sent" + published). That took 15.8-34.9 ms a frame summed on the relay thread, the most of one 23-41 ms (same lines).
- =3 reads all of it minus GPU read-only (38 of the heap's 185 MB are GPU-RO, run 154835).
- GUESS: 180-600 MB a frame of twin reads.
  - At the ~2 GB/s streaming-read figure: 90-300 ms a frame.
  - At =2's measured effective rate: worse.
  - Either way it is far beyond the 16.7 ms frame. It runs on the relay thread before every tell, and on the submitting thread for synchronous submissions.
- Consequence: no hang (no wait cycle), but the game may run at single-digit FPS, so the eye question (one-frame tree / RT flicker) may not be answerable in this launch.
- Smallest fixes, in order:
  - (a) Free and inside the branch: skip the 4 KiB `before` copy in `publish_part_checked` when neither `check` nor `stray` is set. It feeds only the canary and the control: up to ~150 k x 4 KiB of title reads a frame at 600 MB declared.
  - (b) The real fix, I_Lim, the author's own next step: a card-side diff of the declared ranges against a card-side "as sent" mirror, so the CPU reads only the changed runs.
  - (c) Bound the population: full OWN-PUB on argument parts plus the parts host RT reads, and =0 whole sends elsewhere. This needs its own design and refute: `plant::ARGS_ONLY` shows that publishing args-only under exact sends loses resets outside them, so the outside must be whole-sent, not exact-sent.
- **Do NOT add a simple per-landing byte budget.** Bytes left unpublished while another in-air flight still declares them are kept by the exact send with title == record, so a same-value title reset is not sent. That is =1's lost-reset hang shape (run 204016).

**P1-2 (A1 observer attribution: vacuous-zero risk; reading the run, not a safety bug).**
- Sequence:
  - Flight F0 makes a card store into byte b that nobody declared (A1 broken; MEASURED 45-81 B a frame in =2 runs).
  - Before the next whole send of b, a flight F1 whose declaration covers b is in the air at a sync. F1 itself counts: `send_late` numbers F1 before its own sync (host.rs L12268 before the sync in `submit`, L13336). Overlap is common: =2 MEASURED 46-446 MB a frame "deferred to a flight in the air".
  - `send_part_pub` sees `own(b)`. The title did not change b, so b is not sent and the twin keeps F0's byte. The observer counts it as `kept` ("card bytes kept as declared"), not as UNHANDED.
  - At F1's landing, b is published to title memory as if it were F1's.
- Effects:
  - (i) UNHANDED = 0 can co-exist with A1 being broken. Its zero means "no card byte outside every in-air declaration, in the sampled parts" (args 1 in 8, at most 2 a run; others 1 in 1024).
  - (ii) Undeclared card bytes now reach the title when they lie under a later declaration. That is console-equivalent if F0 is title GPU work (LD-A1: one copy). It is wrong only if F0 is a writer of ours.
- Smallest fix: rename the term ("card bytes inside an in-air declaration (declared or not)"). Optionally number the flight after its own sync on the sent-ahead path, as the synchronous path already does. That second change is not needed for safety, since the sync of a flight's own submission precedes its execution.
- For this run: MAX reads "UNHANDED 0" as "none seen outside the declarations", never as "A1 holds".

**P2-1 (leaked book entry gives =1's hazard on that range).** If a numbered flight is never passed to `landed` (any drop path of a `Late::Run` that reaches neither the relay nor the settle site), it stays in `PUB_AIR`. From then on, its declared bytes are always exact-sent, so a same-value title reset over a card count there is lost: run 204016's shape. The sites are the same as =2's book (CODE: the relay L11865, settle L12749, unsent L12275 / L12509 and synchronous sites). Not seen leaking in =2 runs (GUESS from their lines). Watch: `in the air now N` in the OWN-PUB line must not climb steadily; INDIRECT GROWTH must not appear. Fix if seen: an age check that names flights older than N frames.

**P2-2 (R1 aliases: possibly worse than =0 for the address the title wrote; NOT EXERCISED in this config).**
- Sequence:
  - Page P is shown at heap pages A and B. xmem keeps a copy per address (U1, I_Lim). The title stores b through A.
  - In one sync both A and B are named dirty (B for another byte). The send of A puts the new b into both twin copies and the record.
  - The send of B then reads B's stale b, which is not equal to the record, so it is "changed" and goes into both twin copies. The card now reads the stale b through A as well.
- `publish_alias` also has no observer or canary.
- MEASURED run 154835: "pages mapped into the heap 0, aliases 0", so `ALIAS_PAGES` stays 0 and `alias_parts` returns `[part]`. R1 is vacuous in this run (a no-events zero; the observer is xmem's map hook, which is real).
- Fix before aliases appear: send an alias group only from the address the watch named, or leave aliased pages to =0 until xmem carries the write (U1).

**P2-3 (hardening).** `write_twin` in `send_part_pub`, `fill_pub` and `publish_alias` compute `t.mapped + (q - t.start)` without the `q >= t.start && q + PART <= t.end` filter that `mirror_aliases` has. It is safe only while every `ALIASES` address lies inside the twin. `heap_page_shown` is fed only for `in_heap` addresses (xmem.rs L2526), and whether `RANGE` equals `[t.start, t.end)` was not checked. Unreachable with aliases 0. Fix: the same filter.

**P2-4 (pre-existing for =2).** On the synchronous path, a failed `Signal` without device removal skips the fence wait (`signalled` false) and still lands. `GetDeviceRemovedReason` is checked before the landing, so this is the narrow non-removal case only.

**P2-5 (model-accepted).** No deferral (F2) means F1's landing can publish bytes that a later in-air F2 is still writing. In ARCH6-LEAN-1 that is the console's racy visibility before F2's fence (`ownPub_class_d_overlap`): a title reading them before F2's tell races per GX-A10 / GX-A12. Not a defect. Noted because =2's 9.1 item 3 called the same shape a GX-A12 break: the model supersedes that reading.

**P2-6 (pre-existing TOCTOU).** Between `at(k) == record` and the copy in `publish_part_checked`, a title store into the same byte is overwritten. Only bytes the card changed inside a declared range are affected, which is a title race by CP-A25 / GX-A10. Unchanged from =2.

**P2-7 (Unsent site).** `landed(.., Unsent)` publishes a flight that never ran. Its declared bytes where twin != record (other flights' in-air bytes) are published before those flights' fences: the same racy visibility as P2-5. The code comment says the path is not reached.

### Timing switches in the profile (CODE)
- **TWIN_AHEAD=1, TWIN_JOIN=1, TWIN_BESIDE=1.** The sync runs on other threads, but always through `copy_up` -> `send_run` -> `send_part_pub` under the shard and book locks.
  - A sync that started before a flight's numbering whole-sends bytes the card has not yet run.
  - A sync after it exact-sends them.
  - Both are correct, because Execute follows `twinbeside::join` (host.rs L13383-13569).
- **TWIN_LATE=1 with 256 lists in the air.** Many flights are in the air, which makes overlap (P1-2) and large summed declarations (P1-1) the normal case.
- **LAZY_LAND=1, LAND_CHANGED=1.** They change the copy-back of non-twin copies, not the order "fence, then `landed`, then tell" at the relay and settle sites. Lazy landing can make publication later, and bytes stay card-owned meanwhile; that is correct under R5 / R7.
- **SYNC_IN_PLACE=1.** Not the twin's `in_place` (that is VICTORY_TWIN_HOME=title, not set). No =3 path depends on it.
- **HEAP_HOOKS=0.** `patch_owed` returns early (no owed pages), so R4 is NOT EXERCISED in this run.

## S2: reachability and vacuous zeros (profile-reflect62 + VICTORY_TWIN_SYNC_EXACT=3 at launch)
The line is printed by `exact_line` -> `pub_line` at info level under `victory_gpu::heap_twin=info` (in VICTORY_LOG): reachable.

| term in the OWN-PUB line | what a zero means | fires in this config? |
|---|---|---|
| state NOT EXERCISED / ARMED / OBSERVED | its own reachability word: landings of twin-writing flights / any judged byte | yes. Late submission plus declared shader writes (MEASURED 168.5 a frame on the twin, run 154835) |
| `hand-back reached (VICTORY_TWIN_SYNC_EXACT=3` (once) and "EXACT=3 hand-back never ran" | site reachability, both directions | yes (`pub_now` -> `hand_reached`; `hand_never_ran` covers Pub) |
| R7 `unaccounted` | an IDENTITY over the same counters (declared - outside - GPU-RO - no record - unknown - same - conflicts - published). Zero shows only that no branch is missing; it does NOT show correctness | always computed; MEASURED 0 in every =2 run of the same identity |
| `no record` / `never known` / `parts with no record at a send` -> WARN "R2 BROKEN" | NO EVENTS: counted on every send and every publication (not sampled) | yes, observer armed on every path. Expected 0 with launch-time 3 (no live flip; aliases 0, so no regroup; every cover goes through `fill_pub`). No positive control in the shipping config (tests only) |
| OBSERVER (published bytes not the card's) | sampled: only on parts with `check` (1 in 16). Zero means none in the sample | yes when publications run; no positive control in shipping (tests only) |
| CANARY (positive control caught N of 1) | sampled 1 in 16; positive control IN SHIPPING: `canary_control()` at the first `hand_reached` plants a stray byte through `publish_part` | yes. "caught 1 of 1" arms it; a 0 there makes the canary's zeros mean nothing |
| R3/R8 `unaccounted` | identity (unchanged = whole + kept) | always |
| A1 observer UNHANDED (argument parts) + others (sample) -> WARN "UNDECLARED" | SAMPLED (args 1 in 8, at most 2 a run; others 1 in 1024) AND blind inside any in-air declaration (P1-2). Zero = none seen in the sample outside every in-air declaration; it is NOT "A1 holds" | yes: ARG_PARTS is populated (MEASURED 3,333 argument parts known, run 154835); observer state word printed |
| `card bytes kept as declared` (args) | sampled. >0 = bytes =0 would have reverted were kept (the fix acted, mixed with P1-2's undeclared-under-a-declaration bytes); 0 can be a sampling miss | yes: flights are in the air at syncs (MEASURED "syncs with flights in the air 14.4" of 15, run 154835) |
| `title stores over published bytes, sent` | positive control that a reset after a publication goes out; >0 expected | yes once publications happen |
| R1 `heap pages sharing a physical page` / `records dropped at a regroup` | NO EVENTS (xmem's map hook is the observer) | NOT EXERCISED: MEASURED pages mapped into the heap 0, aliases 0 (run 154835) |
| R4 (late send through `patch_owed`) | n/a | NOT EXERCISED: VICTORY_HEAP_HOOKS=0 |
| cost clause: sends / observer reads / whole sync / twin read at landings / publication / book wait | measured timers on the real paths (`copy_up` covers the main sync and the patch) | yes. "twin read at landings .. MB a frame" and "publication .. ms a frame summed, the most of one" measure F3 |
| INDIRECT GROWTH (WARN) | real (host frame line, `live()`) | yes |
| `in the air now N` | not a counter: the book's size. Must stay bounded (P2-1) | yes |

**=0 / count / 1 / 2 unchanged (CODE, hunk by hunk):**
- Every new branch tests `Exact::Pub` (`made_pub`, `mirror_aliases`, `Sent::follow`'s key, `send_run`, `flight_numbered`, `SyncWriter`, `pub_line`, `copy_up`'s timer).
- `hands_back()` and `exact_sends()` add Pub only.
- `landed` and `sync_wants` now test `Exact::Own`, which is identical for 2.
- `land_pub` returns on an empty book.
- The `RunStats::publish` / `exact_line` wording is identical for the old values.
- `hand_now` / `hand_reached` is the same code in the same order.
- `fill_uncovered` is refactored through `uncovered_gaps` with the same effect.
- The one change that touches every value: xmem now calls `heap_page_shown` for every mapped heap page. It is bookkeeping (an `ALIASES` map) whatever the value is; under =0 there are no `drop_records`. With pages mapped 0 (MEASURED) it does nothing.

## S3: host RT inputs (CODE)
**Confirmed for declared writers.**
- `plan_geometry` (hostrt/build.rs L2316-2404: vertex buffer, index buffer, packed indices, decode sources), the transform (L2413-2423) and `instance_pass` with `InstanceSource::Array` (L2518) all get their copy from `geometry_copy` (L2309) -> `shadow::existing` (shadow.rs L12939). Under a parts mode its first choice is `heap_twin::part_known`: the twin's placed copy.
- Their `c.refresh(..)` -> `defer_refresh` is a NO-OP for a placed copy (`update_inner` returns 0 when `self.place` is set, shadow.rs L8900).
- So what the build reads is exactly the twin as the submission's twin sync left it: `heap_twin::sync()` (host.rs L13336) -> `copy_up` -> `send_run` -> `send_part_pub` under 3, for EVERY placed part (F3), not only argument parts.
- A declared card write into such a part is either:
  - kept by the exact send while its flight is in the air (the build, later on the GPU queue, sees it in the twin); or
  - published at its landing, so title memory holds it and later whole sends carry it.
- Under =0 the whole-part send of a title-written part reverted it for one frame: the same mechanism as the tree flicker. So the author's claim holds from CODE. That it is what the user saw at 16:52 stays GUESS until the run.

**Not covered:**
1. Card stores no flight declared (A1, U_Lim): still a one-frame revert. Counted only in the sample (S2), and blind under another declaration (P1-2).
2. `InstanceSource::Pointers` (build.rs L2535: `defer_fill` from title memory at the submission) and the `fill_scratch` fallbacks (transform L2425, instances L2529). These read TITLE memory. Under =3 they see a card write only after its writer landed and published. A writer still in the air at the fill still gives stale bytes (I_Lim: GPU order is not CPU order). Under =0 they never saw such writes at all.
3. Geometry in copies that are not placed (class not taken, or across a part's edge, which is Refused). Their copy-back and refresh machinery applies, not =3.
4. GPU read-only bytes: never published (MEM-A29; no title GPU store belongs there).

## S4: verdict, cost, what to watch, when to stop
**Verdict: RUN WITH CHANGES (recipe only).**
- No P0. The class-(a) lost reset, deferral, lazy-record and alias classes that killed =1 / =2 are closed by construction for declared writes (CODE vs the model). R1 and R4 are vacuous in this config.
- The residual risk is U_Lim: =3 is the first value that feeds card bytes to the title CPU in EVERY twinned part (F3). Any divergence of our GPU output (or a writer of ours) in a declared range now reaches title logic. That is the shape of =2's crashes (TWIN-EXACT-2 sec. 10-11, MEASURED 7 of 7 EXACT>=1 runs failed on 12-06; cause U_Lim).
- A DO NOT RUN is not warranted: the risk is a crash of one launch, not a hang class. Back up the save first.

**F3 cost:**
- GUESS: 90-300 ms a frame at a 2 GB/s streaming read, worse at =2's effective rate. Input: 180-600 MB a frame of declared bytes inside the spans (MEASURED in =2 runs, outside 0).
- Labelled I_Lim (a card-side diff, or a bounded population, would avoid it).
- Measuring line, from the OWN-PUB line's cost clause: `twin read at landings A MB a frame ..., publication B ms a frame summed, the most of one C ms this second (relay .., settling .., synchronous ..)`, plus `sends X ms a frame` and `whole sync Z ms a frame` against =0's ledgered 4-5 ms at the shop (ASK-STAGE-1).

**First launch, in this order:**
1. **Warm-up cost gate.** First 10-20 s after the start spot, read the OWN-PUB line. If `publication` > ~20 ms a frame summed, or `twin read at landings` > ~50 MB a frame, or FPS < 20, STOP (`STOP-RUN`). The launch has then answered F3 (MEASURED) and the correctness counters. Do not spend the user's eye; the next step is fix (a) and then the (b)/(c) design. Thresholds are GUESS, set from the 16.7 ms budget.
2. **Otherwise,** the 60 s window and the eye check at the shop pose and `pose-spot2` with look-backs, recorder on: tree vanish and RT reflection flicker.

**Watch lines:**
- `heap twin hand-back reached (VICTORY_TWIN_SYNC_EXACT=3` once, with `caught 1 of 1`.
- OWN-PUB state OBSERVED; R7 and R3/R8 `unaccounted 0.0`.
- `kept as declared` > 0 (args).
- UNHANDED and its WARN (read per P1-2).
- `in the air now` bounded.
- The cost clause.
- `TWIN SYNC REVERT` line count, against count's 4,949 at the shop (run 154835).

**Stop at once on:**
- device removed / `host GPU device removed`;
- a hang or the title watchdog;
- a crash;
- `CANARY` > 0 or `OBSERVER` > 0, i.e. the WARN `TWIN OWN-PUB OBSERVER/CANARY FIRED`;
- `TWIN OWN-PUB R2 BROKEN`;
- `INDIRECT GROWTH`;
- `in the air now` climbing for > 10 s;
- stretched slabs (v2.3's run 004452);
- the cost gate above.

**Recommended after the launch** (not required before it): fix (a) of P1-1, the rename of P1-2, the P2-3 filter. Exclusions: none recommended.
