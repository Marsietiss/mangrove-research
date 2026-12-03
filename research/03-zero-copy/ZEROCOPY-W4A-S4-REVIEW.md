# ZEROCOPY-W4A-S4-REVIEW (independent review, 2026-12-01)

Read-only: no edit to the branch, no cargo, no game, no card. Reviewer is not the author.
Branch `max/w4a-s4`, worktree `build-w4a-s4`, HEAD `0b5c54a0a`, worktree clean. Diff read:
`git diff 329483a0e 0b5c54a0a` **plus** `git show 329483a0e` (the P1-A hook commit sits at the
base of the given range; it is item 1 of the stage and is reviewed here). Base line:
`max/w4a-s3` 4edfb1651.

Sources used, in the order the rules require:
- Notes graph (`graphify-notes`) and the notes read in full: ZEROCOPY-W4A-2.md, -REFUTE.md,
  ZEROCOPY-W4A-3.md, -REFUTE.md, ZEROCOPY-W4A-S3.md, ZEROCOPY-W4A-S4.md.
- Code graph (`graphify-code`, src-current): `title_memory_changed`, `title_memory_remapping`,
  `relay_land`, `merge_under_writes`, `same_as_reference`, `relay_card_back` (callers/callees,
  then checked line by line in the worktree, which is ahead of the snapshot).
- Kit graph (`graphify-kit`): fence completion / free while GPU work is pending -> SILENT on a
  lock order, the same answer the author records; nothing added by this stage.
- Exa: **not used.** Nothing S4 needs is a web fact (the Windows mapping lock is CODE and a
  MEASURED freeze shape), and the two refutes already carried the web half. Said here because
  the standing rule asks a report that used no Exa to say why.
- Check figures: read from `check-logs/20261201-223032-build-w4a-s4.log` (5237fc41c, full groups)
  and `check-logs/20261201-223523-build-w4a-s4.log` (0b5c54a0a, inplace). Both say
  `inplace 285/3 (3 known); NO NEW FAILURES`; the 3 known are the inherited `bfed02242` card-test
  variant builders (`uint unused;`), named by exact test in `tools/check-groups.json`.
  Not re-run: the target dir was deleted and this review is read-only.

## Verdict: RUN OK for ONE COUNT run at `VICTORY_INPLACE_PRIVATE=gates` (32 lists), with the run
conditions in section 4. **FIX FIRST before S5/S6** for P1-A. **No P0.**
Nothing in the level the switch allows reaches a title-memory write (section 1). The review gate
("no run that holds memory before an independent review") is met by this file for the gates count
run; it does **not** clear any storing stage.

## 1. NOTHING STORES: proof at every level the switch allows

- The store step is exactly one place: `own_wire::land_in` (own_wire.rs:263-285). It counts
  `yes` decisions, adds `STATS.store_noops` / `store_noop_plans`, calls `tk.ran(&t, t.marker())`
  (a model-stage step; the marker is `t.marker()` passed in, never a card read: the note's
  `marker: stub` is honest) and `tk.landing(Results { stale: 0, marker: t.marker(), device_removed: false })`.
  No pointer, no slice, no copy, no protection change, no mapping change. `close_now` and
  `close_landed` only move model state. `line_of` formats.
- Levels the switch allows: `0`, `count`, `loads`, `store`, `gates` (5, 6, 7 refused -> `Level::Off`;
  4 needs `VICTORY_INPLACE_LAND=count`). `take/record/sent/land/close/withdraw/strike/g1/g2/give_up`
  run only when `tickets()` is `Some`, and `start_run()` is called from `own::level()` only when the
  level is `Gates` (own.rs:130-135). At `0`-`store` every join returns at once.
- The port's real store, `host/inplace_land/store.rs`, is **not wired**: its own header says
  "NOT WIRED: nothing in the host calls it (no level of VICTORY_INPLACE_LAND reaches it)" and a
  tree-wide grep for `store::` callers confirms only tests. `inplace_land::active()` (the section-page
  count machinery) keys on `VICTORY_INPLACE_LAND`, not on the private level, and is COUNT ONLY
  (pre-existing, run in games before; nothing written through the opened parts).
- No `level >= Level::Store` (or `== Store`) check exists outside tests (grep of the crate), so
  there is no path where being above `store` turns a store on today. **But see P1-A.**
- Off (default 0): every new call is a call that returns on `tickets().is_none()`. The only
  behavioural-identical exceptions are the two relaxed atomic stores in frame.rs (`PERIOD` in
  `set_interval`, `ORIGIN_MS` in the origin wait), exactly as the note says.

## 2. The hook: where it waits, what it can meet

CODE, checked at every site the note names:
- The wait is only `Own::close` step 6 (own_hook.rs:535-575), reached from `Own::pre` and
  `Own::forwarding`, i.e. from `own_hook::api::{free, protect, remap, alloc_with_base, forwarding, failed}`
  (own_hook.rs:633-756). The `Fence` is `own_wire::fence()` (the tickets + `GATES_CEILING` 1 s).
- Call sites in `victory-hle/src/modules/xmem.rs`, all at the head or after only thread-locals:
  `XMemMapPhysicalPages` 1585 (before `physical()` 1596 and `title_memory_remapping_in` 1616);
  `XMemMapPhysicalPagesScatter` 1737 (after `census::made_by` thread-local and `lift_thread()`,
  which only sets thread priority); `XMemFreeDefault` 655 / 664 (the `guard_unwatched` early
  return at 645 is a different section, `FIDELITYFX_ALLOC_BYTES`, not the private heap);
  `title_virtual_free` 2662 (first statement); `hooked_virtual_free_ex` 2719; `hooked_virtual_alloc(_ex)`
  2699 / 2709; `hooked_virtual_protect(_ex)` 2725 / 2735; `XMemVirtualAlloc` 221 (base non-null).
- `title_memory_changed` / `inplace::title_memory_freeing` take no ticket wait
  (watch.rs:6537-6545; the only wait there is the `cfg(test)` seam). `mapping_held()` is
  `watch::remapping_held_here()` = `CHANGING.0`, set by `title_memory_remapping()`; a thread that
  holds it does not wait and is counted + logged (P2-B for the `_in` variant, below).
- The waiting thread holds **no** lock when it waits: `pre` builds the bar under `OWN` and
  drops the guard before `close()`; `close` step 5's guard is dropped before step 6; step 6
  polls `lease.consumed()` (TICKETS) and sleeps. The relay's close (`close_landed`) takes `LINE`
  then `TICKETS` only. `TICKETS` is a leaf (no call-out under it except the sink after release).
  `QUEUE_ORDER` / `CARD_WORK` are never taken by the hook or by the close.
- Deadlock: I could not construct one. The known shape (a waiter holding MAPPING while the relay's
  `texback::land` needs MAPPING read) is excluded twice: placement at the head, and the
  `mapping_held` skip (with `a_free_hook_never_waits_with_the_mapping_lock` and its hang variant,
  own_wire/tests.rs:64-140). The `settle` path takes `QUEUE_ORDER` only briefly and never waits
  under it.
- Cost: the wait target is the model's **global** low-water (`consumed >= newest at the bar`), so a
  free waits for the whole line, not only for blocks of the freed range (design P2-2, known).
  Bounded at gates by 1 s, normally by one landing. Run G must print it (section 4).

## 3. Ticket lifecycle

- One per plan: `card_gather` -> `CardTake.ticket` (host.rs:9000-9007); `card_record` re-asks and
  records (host.rs:9548-9552); SENT at `send_late` 10560, the published sender 10663,
  `execute_own_marked` 10751, all before the flight joins `LINE`; FENCED/RAN/LANDED at the head of
  `relay_land` (10168-10180); closed in the `LINE` section after the whole telling loop and before
  the notify (10222-10229). Synchronous plans end at `card_done` -> `close_now` (9586-9592).
  Withdrawal (no plan) closes with no strike and no ERROR (9022, 9078); a dropped take is E3
  (strike + ERROR + `dropped`), a dropped **SENT** ticket is `Fatal::SentDropped` and never closes
  (own_state.rs:483-516) so no hook is released into a store.
- No leak found: MAY/Recorded tickets close through `withdraw`, `Drop`, or `card_done`; SENT ones
  close at `relay_land`/`card_done`; a dropped SENT ticket is fatal (process ends) instead of a
  silent leak. The `Drop` path takes no lock (lock-free stack drained by the next `TICKETS`
  section).
- Audit case `a_pending_page_is_stamped_while_another_asking_guards_it` (pending.rs:65-102) is
  real and its must-fail is real: `Flaw::DropStampWhileGuarded` removes the strike at the
  intermediate close (own_state.rs:592-601) and the variant test asserts the block then gets a
  fresh MAY. It is a model-level "page/stamp"; the note correctly says the real write-watch asking
  is S7's and re-owed there.
- G1 granularity: `merge_under_writes` now strikes each `stale` page (shadow.rs:6074-6083), not
  the joined busy range (`git show 5237fc41c` shows the before/after). Page numbers are absolute
  (`page * PAGE`, same expression as the tile-lists use on the same page list), so the block ids
  match the take's. Correct as read. Test gap: P2-C.

## 4. Findings

### P0
None.

### P1-A (before S5/S6; not a blocker for this count run) - `Level::Gates` is ordered **above**
`Level::Store`
own.rs:60-71 makes `Off < Count < Loads < Store < Gates` (test own.rs:746 pins it). Nothing reads
`>= Level::Store` today, so gates is safe now. When S5/S6 gate a store on `level >= Level::Store`
(the natural reading of the enum), `gates` **and** `canary` satisfy it, and "gates stores nothing /
canary stores only in our block" breaks silently.
Smallest fix: put `Gates` **before** `Store` (the design's own order is 0 / count / gates /
canary / ...; `store` is a legacy name), or add `fn stores(level) -> bool` and use it at every
store gate; add a test `gates_is_not_above_any_storing_level`. One line of enum order + the test.

### P1-B (for the run) - run G has no pre-registered stop line in the note, and a run without the
relay shape measures the wrong path
The gates level does not enforce `supported::precondition`; it only prints the first unmet one at
the end of the 5 s line (`canary precondition: ...`). The tickets then measure whatever `late` /
`relay` / `relay_copy` / `late_most` / `WC_NO_BACK` / `UNIFIED_BACK` the launcher happens to have,
including the non-relay `settle` landing (P2-A). Without written stop lines a zero (or a large
number) cannot be judged (CONDUCTOR: "a zero without [a must-fail] proves nothing").
Adopt before the run, all from what the line already prints:
- VOID if `canary precondition` is anything but `all met` (that is: the config the S8 decision will
  use), and VOID if `made` is 0 (no block in scope: the run measured nothing).
- STOP (STOP-RUN + end) on: any `ceiling hits` > 0, any `mapping-held` > 0, any `inplace ERROR`
  line, `open` not back to 0 within a couple of frames after world entry, hook wait summed
  > 1 ms/frame over 120 s (the design's bar), or a single hook wait > 50 ms after world entry.
- 32 lists; `VICTORY_LATE=1`, `VICTORY_RELAY=1` (the precondition shape), `VICTORY_INPLACE_LAND=count`,
  `VICTORY_INPLACE_PRIVATE=gates`; the level's one line at start-up must say `level gates`.

### P2-A - the `settle` landing closes a ticket before the same batch's `Late::Write`
`Host::settle` (host.rs:10795) is only reached when `relay()` is false (it returns at once with the
relay). Its item loop calls `card_done` per `Late::Run` (10920), which lands and closes the ticket
via `close_now`, while the `Late::Write` items of the same batch (pushed after the Run at 10566)
run later in the same loop. So on the non-relay path the note's "closed after the telling" is false.
Nothing stores at gates (counter timing only) and every storing level requires the relay, so this
is a claim/precision issue today and a trap if the relay precondition ever loosens.
Smallest fix: mirror `relay_land` - take `card.ticket` into a local `Vec` and close it in one
`close_landed` after the loop (the `line()` guard is already there at 10935); or state the
qualification in ZEROCOPY-W4A-S4 section 2.

### P2-B - `mapping_held()` is blind to `title_memory_remapping_in` (stripe writes)
`remapping_held_here()` reads `CHANGING.0`, which `title_memory_remapping()` sets; the `_in`
variant (`watch.rs:6113`, used at xmem 1616/1692/1852/1904/1910/1949/2002) is not shown to set it.
No such holder reaches a hook today (all hook sites are at heads, the stripe holds come after), so
this is the belt-and-braces only. Fix when convenient: set `CHANGING.0` in `title_memory_remapping_in`
too, or assert the property in a test over those seven call sites.

### P2-C - the G1-range test cannot fail if the shadow call site reverts
`a_strike_names_the_blocks_of_its_range_and_not_their_neighbours` (feeds.rs:244) drives `strike_in`
directly; it pins the strike function's granularity (real), but reverting 5237fc41c to
`g1(a, e)` would not fail any test. The commit's title ("the test the G1 precision rests on")
overstates it. Cheapest honest close: a `cfg(test)` variant of the shadow loop that passes the
joined range, plus an assertion in a test that drives `merge_under_writes`; or retitle the test.

### P2-D - `withdraw` is silent for a ticket past MAY
`Tickets::withdraw` (own_state.rs:947-955) closes only `Stage::May` and does nothing otherwise: no
close, no strike, no ERROR - a latent hook-stall if a future path withdraws after record. Today
both callers withdraw before record (card_take 9022, card_record 9078). Add
`debug_assert!(t.stage() == Stage::May)`.

### P2-E - the 1 s ceiling is tied to the tickets' presence, not to the level
`own_wire::fence()` sets `ceiling` whenever `tickets()` is `Some`, and `start_run()` is called only
at `Gates`; an S8/S9 store level will start the same tickets and inherit the 1 s ceiling, which
GX-A12 says must not exist where a store exists. At S8 make `ceiling` key on the level.

### P2-F - the sink is `fail()` and `fail` diverges, including from `Ticket::Drop`
A dropped SENT ticket calls the sink from `Drop`; if that happens during an unwind (e.g. a
`relay_land` panic), a second panic aborts instead of reporting. At gates a sent drop is a stop
line anyway; note it for the played runs (P2-1 of W4A-3 wants strike+drain+resync, not `fail`).

### P2-G - `store.rs` (unwired) still describes a blended read-modify-write
Its header says a partly changed dword is "one load of the title's dword, the card's changed bytes
put in, one 32-bit store". That contradicts the signed-off byte-exact form ("bytes only one
changed stay") and the W4A-2-REFUTE finding that RMW of a neighbour must never happen. It is dead
code today; it must not become S5/S6's base. Say so where S5 is briefed.

## 5. Contract map (rule -> S4 -> standing -> test)

| Rule | What S4 does | Standing | Test |
|---|---|---|---|
| LD-A18 / GX-A10 (+ MEM-A5/A9/A10 for the calls) | free/decommit/protect/remap wait for tickets at the head, 1 s ceiling at gates | stricter than the contract's title duty (the title must fence; we wait) - kept for the measurement; ceiling is a gates-only allowance, said | `a_free_hook_waits_for_the_open_tickets_and_counts_the_wait`, `the_hook_wait_at_gates_ends_at_the_ceiling_and_counts_it`, `a_free_hook_never_waits_with_the_mapping_lock` (+2 hang variants) |
| WT-A1 (title stores never wait) | nothing on the title's store path; `kernel_will_write`/`writing` stay hook-free | untouched at gates | `kernel_will_write_and_writing_stay_hook_free` (static-text check: weak, P2) |
| LD-A27 / WT-A20/A23 (kernel writes) | `KERNEL` strikes and bars for the run; an open ticket counts "would wait"; the wait is S5/S6 | counted, not enforced | `a_file_read_bars_the_block_for_the_run_and_would_wait`, `the_cpu_write_kinds_strike_with_their_cause` |
| GX-A17 / CP-A25 (ticket inside the take; a held list holds none) | ticket made in `card_gather` under the submission lock; a take that became no plan is withdrawn | kept | `a_plan_with_blocks_in_scope_gets_a_ticket_and_a_plan_without_gets_none`, `a_withdrawn_take_is_no_fault_and_a_dropped_one_is` |
| GX-A12 (told after landing) | relay closes after the whole telling, before the notify; the null-event give-up gate counts, never waits | kept on the relay path; **not** on the non-relay `settle` path (P2-A) | `a_ticket_is_closed_after_the_telling_not_at_the_landing`, `the_null_event_gate_runs_and_counts_but_takes_no_wait_at_gates` |
| GX-A21/A22 (period) | period < 3 makes every take NO; `gates` is accepted only with the count it adds to | kept | `level_gates_is_taken_as_given_and_hooks_are_on_from_loads` (+ S3 period test) |
| GX-A20 (SILENT: our cap/window) | 4 live per block; 25 ms / 1 token at record; 38 ms / 2 tokens at land | ours, counted, not title-visible (nothing stores) | `the_fifth_live_ticket_is_no` (S3), window tests (feeds.rs:330-365) |
| LD-A1/A14/A15, CP-A25 stale byte | not exercised: no byte stored | not exercised (S5+) | - |
| WT-A23 (SILENT: a title write into a pending destination) | a kernel read bars the block for the run | ours stricter | as above |

No rule is **broken** at gates: no byte, protection, mapping or query changes; the waits the design
adds are on the title's own memory calls, counted and capped, and are the user's open WT-A1
question for any level that stores (**not** signed).

## 6. Must-fail controls: do they fail?

- P1-A pair: real (the `blind` variant waits to its ceiling; the seam variant hangs) - good.
- Sent drop / withdrawn / dropped: real (`SentDropped` + consumed unchanged; E3 strike/ERROR).
- Store no-op: `at_gates_the_store_step_is_a_counted_no_op` shows the counter; the "bad variant"
  omits `ran` and shows the model refuses a YES landing at FENCED - a real invariant, but it cannot
  prove **absence** of a store (that is this review's job, section 1). Accept as structured.
- Audit case: real variant (`Flaw::DropStampWhileGuarded`). Good.
- MAY conditions / window / barred allocation: each has a true must-fail (atomic-writer variant,
  TokensOnly, barred). Good.
- G1 range: invariant real, call-site coverage missing (P2-C).
- The rest (line text, level table, below-gates) are ordinary tests; fine.

## 7. The 6 P1 of ZEROCOPY-W4A-2-REFUTE: answered in S4 or still owed

| P1 | Status after S4 | Owed |
|---|---|---|
| E3 + E11 hang (dropped take) | **ANSWERED**: `Drop` never locks, low-water mark, SENT drop is fatal, the hook is released by a drop; wired tests in answers.rs | - (keep the tests) |
| Give-up / early-told waits | **HALF**: the null-event give-up gate runs and counts, never waits (fence.rs:121-127); early-told frame events are the window rule, printed but not exercised | the 3+ window and early-told counts at S6/S8 |
| E10 two plans / stale rest | **NOT in S4**: `stale: 0` and `marker = stub` are constants; nothing fetched or put | S6 (`a_stale_rest_does_not_overwrite_a_newer_store`) |
| Strike cannot cancel a queued pass | **ANSWERED as wording**: strikes counted, YES kept; the window is a predictor, said | the window numbers from run G |
| Canary starvable + allow-list | **NOT in S4**: S2's empty table + preconditions; the min-looks VOID test is C1/S8 | C1, `a_starved_canary_voids_the_run`, the pair list |
| Witness credits any CPU writer | **NOT in S4** | S7 (watch-named exclusion + A3) |
| (+ P1-5 CP-A20 copy wait; + W4A-3 P1-E sign-off) | **NOT in S4**: no CPU-put wait wired; **WT-A1 sign-off still NOT given** | S5/S6; ask the user before any title block is IN |

## 8. What I tried and could NOT break

- Any route from `VICTORY_INPLACE_PRIVATE=gates` to a title-memory write (store.rs unwired; no
  `>= Store` check; `land_in` only counts; the frame atomics are the only new stores).
- The off-path: every new call returns on `tickets().is_none()`; no lock, no count; the two
  frame.rs atomics are the only cost.
- A deadlock through the hook: waiter holds nothing; the MAPPING holder never waits; close is
  LINE -> TICKETS only; TICKETS is a leaf; OWN is dropped before the wait; `take_in`/`pre` both
  order OWN -> TICKETS.
- A SENT ticket released early or a MAY/Recorded ticket leaked: withdraw/Drop/card_done/relay close
  cover every exit I could find; a dropped SENT ticket is fatal, not a close.
- The must-fail variants: none passes its fixed test (audit case, sent drop, mapping-lock hang,
  MAY conditions, window).

## 9. What is still owed before S8 (canary) / S9 (one, eight)

C1 and run G; the independent review of S3-S7 (not only S4); P1-A reordered; P2-A/E/F settled or
said in the design text; the real `stale` / `marker` results, the entry settle, the file-read /
DirectStorage wrapper after its lock test, P2-4's bar; the canary floor and VOID test; the witness;
the CP-A20 put wait; **and the user's WT-A1 answer** (the title-thread waits are not signed off;
`gates` runs them only because nothing stores). WT-A1 sign-off is **NOT** given by this review.

## 10. Files read (for the next reviewer)

own_wire.rs (all), own_wire/{tests,feeds,answers,sources}.rs, own_state.rs (Ticket/Tickets/stages/
strike/resolve/close/record/may), own_state/pending.rs, own_hook.rs (Fence, pre, close, api),
own.rs (Level/level_of/hooks_on/armed/current), own_count.rs (block_ids/may_holds/cause_of_kind/
cpu_wrote), host.rs (card_gather 8940-9010, card_take 9010-9035, card_record 9067-9570, card_done
9586-9600, relay_land 10161-10235, send_late 10524-10610, send_published 10633-10670,
execute_own_marked 10733-10760, settle 10795-10950, submit 11640-11690), shadow.rs 5769-5785 and
6020-6090, fence.rs 95-135, frame.rs 93-120/149/418, watch.rs 5875-5905/6537-6545,
xmem.rs 130-160/195-240/640-680/1570-1630/1725-1760/2650-2740, supported.rs 160-200, perf.rs
1029-1040, store.rs head, tools/check-groups.json.