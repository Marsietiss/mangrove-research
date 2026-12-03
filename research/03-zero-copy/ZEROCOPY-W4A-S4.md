# ZEROCOPY-W4A-S4: the tickets in the host, level `gates` (Sonnet, 2026-12-01)

Branch `max/w4a-s4` (worktree `build-w4a-s4`) off `max/w4a-s3` 4edfb1651. **Nothing stores into title memory.** One commit per item, all behind `VICTORY_INPLACE_PRIVATE` (launch only). Levels `0`, `count`, `loads`, `store` are untouched and byte-identical (tests named per item). No game, no card run.
Kit 10.0.26100.9661, own words, rule ids of `docs/contracts/`. Labels KIT / MEASURED / CODE / EXA / DESIGN / GUESS. Lines are those of the worktree (S0 moved them); the code graph (src-current) is about 59 lines behind it.

## Commits

| # | Commit | What |
|---|---|---|
| 1 | `329483a0e` | S4 item 1 (P1-A): the free / decommit / protect / remap hook waits for tickets at the head of the call, never under the mapping lock |
| 4 | `e3030710c` | S4 item 4: the model's refused-by-reason counters, `strike_known`, `withdraw`, and the audit case (a pending block guarded by another asking is still stamped) |
| 2,3,5 | `ad6f6b05b` | S4 items 2, 3, 5: the tickets at the host's edges and every gate that has an input, counted; nothing stores |
| 3 | `5237fc41c` | S4 item 3: G1 strikes the stale pages themselves, not the whole busy range it was found in |
| 3 | `0b5c54a0a` | S4 item 3: the test the G1 precision rests on (a strike names the blocks of its range, not their neighbours) |
| 2 | `583a01177` | S4 item 2, the host's joins: one ticket per plan through CardTake, CardPlan and the flight, closed after the telling; the gates line at 5 s |
| doc | `ac2cdfd1b`, `7291f06e5` | the level's help text and doc comments say `gates` is built (nothing stored); canary, one and eight stay refused |

Read first (in full): PROJECT.md (not 'Now'), CLAUDE.md, AGENTS.md, CONDUCTOR.md, MAX-MORNING.md top, the WORKBOARD tail, ZEROCOPY-W4A-3.md (all), ZEROCOPY-W4A-3-REFUTE.md (all), ZEROCOPY-W4A-S3.md (all), API-NOTES-AUDIT-1.md lines 80-172. Resumed by a second agent at 329483a0e after the first session's stop: the uncommitted wiring was read line by line, compiled, tested, split into the commits above, and this note was written; nothing in it was discarded.

## 0. What `gates` is (and is not)

`gates` makes the tickets of ZEROCOPY-W4A-3 section 2 A2 real in the host and runs every gate that has an input without any store. Per plan: one ticket, made at the take, decided MAY / NO per block, asked again at record (YES / NO), SENT when the flight joins the line, FENCED / RAN at the head of the landing, LANDED, closed in the line section of `relay_land` after the telling. **The store step is a counted no-op** (`store no-ops`): the plan has no store pass, no arena, no marker word is written; the ticket takes the RAN step with its own marker number so the stage order of the model is exercised, and that number is NOT a read of the card (said in the line as `marker: stub`). Nothing is stored, nothing in H, notes, the compare or the landing changes: `relay_card_back` and `card_done` run as they do at `loads`.

Differences from W4A-3 section 4's line for `gates` ("every decision NO, no wait taken"): the user's S4 order lets the free / decommit / protect / remap hook wait for tickets that exist, since none stores. So the decision at record can be YES (counted, nothing follows it) and the hook waits. The other title-thread waits are NOT taken at `gates`: the null-event gate, G1 and G2 run and count "would wait"; the file read / DirectStorage wrapper and the entry settle are **not built at all** in this tree (section 3) — the first count is not a zero, it is absent, and the note says so. The WT-A1 sign-off question on title-thread waits stays open (section 6).

## 1. P1-A: where the hook waits, and the locks it can meet (item 1)

**Finding (refute P1-A, confirmed by reading).** CODE: `watch::title_memory_changed` (watch.rs 6523) is reached from `title_memory_unmapping` (6257) and `title_memory_remapped` (6242), whose callers in `xmem.rs` (418-450, free_guarded_unwatched, `change`, `map`, `unmap`) hold `Remapping` (MAPPING write, or all its stripes). The relay lands a flight with a texture read-back in `texback::land_with`, which takes `reading_range` = MAPPING for reading, blocking (texback.rs 417, MAX-FREEZE-LOCK-1 "stripes(R)"). A ticket wait there never ends: the relay is behind the lock the waiter holds.

**Design.** The wait is in exactly one place: `Own::close`, step 6 of `own_hook.rs` (`while lease.consumed() < a`), which the `own_hook::api` wrappers (`free`, `protect`, `remap`, `alloc_with_base`, `forwarding`, `failed`) call at the **head** of the title's own calls in `xmem.rs`. Checked at every site (code graph `explain` of `title_memory_changed` and `title_memory_remapping`, then grep):
- `XMemMapPhysicalPages` 1585: `own_hook::remap` is the first statement; `physical()` (1596) and `title_memory_remapping_in` (1616) come after.
- `XMemMapPhysicalPagesScatter` 1737: the hook is before `scatter()`, which takes `Remapping` at 1949 / 2002.
- `XMemFreeDefault` 655 / 664, `title_virtual_free` 2662, `hooked_virtual_*` 2699-2735 and `forwarded()` 140: none holds `Remapping` or `physical()`: `title_memory_remapping*` is taken only at xmem.rs 418, 436, 1616, 1692, 1852, 1904, 1910, 1949, 2002 and none of those lies inside a function that has called the hook before it (the hooks are at the heads, and the later takes are in `scatter` / `change`, entered after).
- **Not hook-headed:** `map_alias`, `map_aliases` (1852-1910), `free_guarded_unwatched` (436): they act on views of physical-page sections (and the guard-unwatched section), not on a private heap. A private heap block is never in them. Recorded, not a hole.
- `title_memory_changed` and `inplace::title_memory_freeing` take **no** ticket wait. Test `the_change_of_mapping_takes_no_ticket_wait` (real `title_memory_unmapping` under real `Remapping` with a ticket open and the relay behind the mapping lock) and its variant `a_ticket_wait_inside_the_change_of_mapping_hangs_bad_variant` (the wait placed in `title_memory_changed` by a `cfg(test)` seam: it hangs until the ceiling).
- Belt and braces: `Fence::mapping_held()` (`watch::remapping_held_here()`, the `CHANGING` thread-local that `begin_remapping` sets): a hook that finds its thread holding `Remapping` does not wait, counts `held` and logs ERROR. Nothing stores at `gates`, so skipping costs nothing there; at a level that stores it is `fail()` (S8). Tests: `a_free_hook_never_waits_with_the_mapping_lock` (must pass: hook returns in under 400 ms with the relay blocked) and `a_free_hook_that_waits_with_the_mapping_lock_hangs_bad_variant` (the `Gate::blind` variant waits to its ceiling: must hang).
- Waits taken with nothing held: `a_free_hook_waits_for_the_open_tickets_and_counts_the_wait`.

**How long the hook can wait at `gates` (said, counted).** Until every ticket issued before it is closed (`newest()` read in the same OWN section as the bar, N5) or `GATES_CEILING` = 1000 ms, whichever first; a ceiling hit is counted and does not store anything (nothing stores). At a level that stores there is no ceiling (GX-A12, WT-A1 sign-off). The ticket in flight lives about one frame of the late path (take to landed, window rule 25 ms / 1 token record, 38 ms / 2 tokens stop), so the wait is expected to be tens of ms at worst; **GUESS** until run G prints `hook waits n, longest ms`.

**Locks the wait can meet** (the thread waiting holds NONE of them; the table is also the order of the code, outer first):

| lock | who takes it | relation to the wait |
|---|---|---|
| title's own locks | the title | not ours; unknown (the open WT-A1 question) |
| xmem `physical()` table, `Busy`, `urgent_guards` | xmem map calls | taken AFTER the hook (head of call) |
| MAPPING (`title_memory_remapping*`, write) | map / unmap / free paths | taken AFTER the hook; never held in it (`mapping_held`) |
| MAPPING stripes (read: `reading_range`, `title_memory_reading`) | relay `texback::land`, copies | the relay takes it BEFORE it closes; so a waiter holding it (read or write) can never be released |
| views' lock (`inplace::VIEWS`), guards' lock (`GUARDS`) | `title_memory_changed`, `views_gone`, writes asking, relay landing | order MAPPING -> views -> guards; never held across a wait |
| submission lock -> `QUEUE_ORDER` -> `CARD_WORK` | `submit`, `card_gather`, `card_record` | the hook never takes them; the ticket is made and recorded under them |
| `LINE` | submit (join), relay (take, close) | `LINE` -> `TICKETS`; the relay closes in the `LINE` section |
| `OWN` (registry) | hooks, `make_ticket` | `OWN` -> `TICKETS` (N5: the ticket is issued inside the OWN section); the wait itself runs with `OWN` dropped |
| `TICKETS` (the model's leaf mutex, `Shared.line`) | everything above, inside | a leaf: no other lock is taken under it; the sink (`fail()`) is called after it is let go |
| `texback::land` | relay | takes MAPPING (read) first; it is why the wait is outside MAPPING |

Notes graph (`graphify-notes`, query "free hook waits ... mapping lock"): ZEROCOPY-Z1-STORES R3-4 O4 had already placed the pre-hook "before `Busy::begin`, `urgent_guards` and `physical()`, nothing held"; this is that placement kept. MAX-FREEZE-LOCK-1 "lock pairs that can chain": PHYSICAL -> stripes(W) -> {views, ...} -> GUARDS; stripes(R) -> texback land. Kit graph (`graphify-kit`, query on fence completion / free while GPU work pending): KIT SILENT on a lock order; the pages found (`ID3D12Fence::SetEventOnCompletion`, `XMemFreeDefault`, thread locking, fence hangs) state only that a blocking wait on a fence ends when the value is reached (GX-A12). Nothing in the kit says a free waits for the GPU.

## 2. Items 2, 3, 4, 5: what was built

**Item 2, the host's joins (CODE, `583a01177`).**
- `card_gather` (host.rs 8994): ONE ticket per plan that declares something in scope, made inside the take, under the submission lock (with the relay, `QUEUE_ORDER` is held from here to the queue). `own_wire::take` reads the ranges the submission's shaders may write, per copy (`declared` after `carded()` and `picked::with`).
- `card_record` (9551): asked again with what the plan really holds: `flown`, the counting side still says MAY (`may_holds`), no lazy or picked range of the block, every range of it compared (`room`).
- `sent` at the three sites where a plan joins the line (`send_late` 10563, the published-split sender 10663, `execute_own_marked` 10751), inside the `LINE` section. From SENT a drop is `Fatal::SentDropped` through the sink (`fail()`), never a close (P1-B).
- `land` at the head of `relay_land`'s telling loop (10174), the ticket taken out of the plan; `close_landed` in the same `LINE` section as `landed_items`, after the whole telling and ahead of the notify (10229). `card_done` lands and closes a plan that never went through the relay's landing (`close_now`, 9589) — the synchronous submit path (11944/11951) and the settle's.
- `withdraw` where a take became no plan: `card_take`'s `card_ready` false (9022) and `card_record`'s no-work-area (9078). No strike, no ERROR line (unlike a drop, E3).
- A take whose ticket is never recorded and simply dropped closes itself at MAY (S3 `Drop`), and the low-water mark still rises.
- Order kept (refute P1-B / A2): `Drop` never takes `LINE` (lock-free stack drained by the next `LINE` section); `CARD_WORK` is taken after the `CardTake` destructuring, so a dropped ticket locks nothing the sender holds.

**Item 3, the gates and the strike sources (CODE, `ad6f6b05b`).**
- `own_count::cpu_wrote` (766): every CPU write of ours strikes the blocks it touches; `cpu::KERNEL` (a file read or a DirectStorage read) is `Cause::FileRead` — permanent bar. A kernel read that meets an open ticket counts `kernel would wait` (the wait itself is S5/S6's wrapper; its lock test is owed).
- `shadow::merge_under_writes` (6080): G1 — a title write seen in a block with a ticket open strikes it; counted `G1 n (ticket open m)`; the gate's settle is not taken at `gates`.
- `shadow::same_as_reference` (5775): G2 — "cannot tell" for a block with a live ticket is counted (`G2 unknown`), not waited on.
- `fence::set_event_on_completion` (fence.rs 126): the null-event give-up gate (A3.1) runs between the two stands and counts whether it would have waited; no wait at `gates` (answer to P1-E's row; the wait is S8+).
- The 5 s line (host.rs 15963, in the meter): made / closed / open, refused by reason (`Why::NAMES`), window refusals by tokens and by ms, cap hits, age histogram, store no-ops (marker: stub), hook waits / longest / ceiling / mapping-held, the gates, stop lines, and the first precondition `canary` would fail on this run (`supported::precondition`; `replan_ask` / `replan_take` are false here because this tree has no re-plan fix — S0 was to take it in).

**Item 4, the audit case (CODE, `e3030710c`).** The owed case from API-NOTES-AUDIT-1 ("Opening dropped unstamped"): `a_pending_page_is_stamped_while_another_asking_guards_it` — two tickets name one block, the other asking strikes it, the first leaves while the second still guards: the block stays pending (not OUT), and goes OUT when the last one closes; a later take is refused. Must-fail variant `a_pending_page_dropped_unstamped_while_guarded_leaves_the_block_open_bad_variant` (`Flaw::DropStampWhileGuarded`: the leaving ticket takes the strike with it; the block is never put out and a later take gets a MAY). Third test: a dropped ticket of a guarded block is counted and its strike is stamped at the last close. The real asking / page stamps of A6 step 1 do not exist before S7; the case is owed again there with the real asking (S3's note said the same).

**Item 5, the refute's answers in the host's shape (CODE, `ad6f6b05b`, `own_wire/answers.rs`).** P1-B: a sent plan dropped in a batch is fatal (`SentDropped`) and never releases a hook; a plan dropped before it was sent closes and strikes (E3); a plan dropped inside the line section does not hang. P1-E: the null-event gate runs and counts without waiting, and the control shows the wait it counts as "would" takes as long as the ticket is open.

## 3. What `gates` does NOT take, and what is not built

| wait | at `gates` | why / owed to |
|---|---|---|
| free / decommit / protect / remap | WAITS (1 s ceiling), item 1 | the user's order: none stores |
| null-event give-up | runs, counts "would wait", no wait | P1-E; the wait is S8+ |
| G1 / G2 | strike / count; no wait | the settle is after H moves, which `gates` does not do |
| file read / DirectStorage | strikes and counts "would wait"; **the wrapper is not built** | its callers' locks were not re-read (refute section 8); S5/S6 |
| entry settle | **not built** (no settle point exists in this tree) | S5/S6 with the store path; the count is absent, not zero |
| modmenu `kernel_will_write` (P2-4) | stays hook-free (test); a write through it is **not** struck | the bar is S6's; `watch::kernel_will_write` and `writing` must never wait (test `kernel_will_write_and_writing_stay_hook_free`) |
| read-backs, texture ranges, `Late::Write` targets, place copies | **not wired** (no strike, no count) | S5/S6, where a store makes them load-bearing; at `gates` nothing stores, so a missing strike cannot be title-visible — it only leaves a "would wait" unprinted |
| title's own store into a block | never waits (WT-A1) | the strike is the answer; nothing stores |
| STALE / marker / removed device | `stale: 0`, `marker = stub`, not removed | S5/S6 read the real results; at `gates` the calls are exercised, the values are constants |

## 4. Switch table

| switch | kind | values | default | at `gates` |
|---|---|---|---|---|
| `VICTORY_INPLACE_PRIVATE` | launch | `0`, `count`, `loads`, `store`, **`gates`**, `canary`, `one`, `eight` | `0` (also `count` and up need `VICTORY_INPLACE_LAND=count`) | `gates` = the tickets and every gate above, nothing stored; `canary` / `one` / `eight` still refused at launch (`Level::Off`, one line) |
| `VICTORY_INPLACE_LAND` | launch | `count` | `0` | must be `count` for any level > 0 |
| `VICTORY_LATE_WAIT` / `VICTORY_RELAY` / `VICTORY_RELAY_COPY` | launch | as before | as before | not gated by S4; `supported::precondition` names whichever `canary` would need and this run lacks (`relay_exact` = `VICTORY_RELAY=2`) |
| `VICTORY_WC_NO_BACK`, `VICTORY_UNIFIED_BACK`, `VICTORY_LAZY_LAND`, `VICTORY_SETTLE_ROOM`, `VICTORY_FLIGHT_CAPTURE` | launch | as before | as before | reported by the line's `canary precondition`, not enforced at `gates` |

Live hold: not built; a live change of `inplace_private` is not offered (launch only). Off = the old path: `own_wire::tickets()` is `None`, `on()` is false, every join and hook returns before it does anything; the level below `gates` picks the same code as before. Two exceptions that cost and do not alter behaviour: `frame.rs` stores the title's period and the time of the last origin wait at every level (two relaxed atomic stores), and the hooks in `shadow.rs` / `fence.rs` / `own_count.rs` are calls that return at once (no lock, no count) when the level is off.

## 5. Contract map (rule -> what `gates` does -> standing -> test)

| Rule | What the stage does | Standing | Test |
|---|---|---|---|
| LD-A18, MEM-A5 / A9 / A10 (a free / protect / remap waits for what writes it) | the hook waits for the tickets in flight at the head of the call, 1 s ceiling at `gates`, no ceiling where a store exists | kept for the measurement; the ceiling is a `gates`-only allowance, said | `a_free_hook_waits_for_the_open_tickets_and_counts_the_wait`, `the_hook_wait_at_gates_ends_at_the_ceiling_and_counts_it`, `a_free_hook_never_waits_with_the_mapping_lock` |
| WT-A1 (no title store waits or faults) | nothing on the title's store path can wait; strikes only | untouched | `kernel_will_write_and_writing_stay_hook_free`; S6 owes the card-stopped case |
| LD-A27, WT-A20 / A23 (kernel and DirectStorage writes) | `cpu::KERNEL` strikes and bars for the run; a kernel read of an open block counts "would wait"; no wait | counted, not enforced (wrapper S5/S6) | `a_file_read_bars_the_block_for_the_run_and_would_wait`, `the_cpu_write_kinds_strike_with_their_cause` |
| GX-A17, CP-A25 (tickets at the take inside the submit call; a held list holds none) | the ticket is made in `card_gather` under the submission lock; a plan that never became one is withdrawn | kept | `a_plan_with_blocks_in_scope_gets_a_ticket_and_a_plan_without_gets_none`, `a_withdrawn_take_is_no_fault_and_a_dropped_one_is` |
| GX-A12 (told after landing; a null wait ends only at the value) | the ticket closes in the `LINE` section after the telling; the give-up gate counts, never waits, at `gates` | kept in the model; the wait is S8+ | `a_ticket_is_closed_after_the_telling_not_at_the_landing`, `consumed_rises_after_the_telling` (S3), `the_null_event_gate_runs_and_counts_but_takes_no_wait_at_gates` |
| GX-A21 / A22 (frame period) | period 1 or 2 makes every take ineligible; period read from `set_interval` | kept | S3 `a_period_below_three_refuses_the_level`; `level_gates_is_taken_as_given_and_hooks_are_on_from_loads` |
| GX-A20 (SILENT: our own cap and window) | 4 live per block, the 25 ms / 1 token window, 38 ms / 2 token stop | ours, counted, not title-visible (nothing stores) | `the_fifth_live_ticket_is_no`, `window_refusals_are_counted_by_what_made_the_plan_late`, `a_window_in_tokens_only_counts_no_ms_refusal_bad_variant` |
| LD-A1 / A14 / A15, CP-A25's stale byte | not exercised: no byte is stored at `gates` | not exercised (S5+) | - |
| MEM-A11 / A14 / A16 / A26 / A33 (map, protection, query, aliases) | no call changes; the hook does not map, protect or query | kept | item 1's `the_change_of_mapping_takes_no_ticket_wait` |
| WT-A23 (SILENT: a title write into a pending destination) | a file or DirectStorage read of a block with a ticket bars it for the run | ours stricter (bar, not SILENT use) | `a_file_read_bars_the_block_for_the_run_and_would_wait` |

Nothing at `gates` is title-visible: no byte of title memory is written, no protection or mapping changes, no wait is taken on the title's stores. The waits the design adds to the title's own memory calls (free / decommit / protect / remap) are the user's open WT-A1 question (refute P1-E) and are NOT signed off for a level that stores; at `gates` they are counted and capped.

## 6. Tests and the check

- `cargo test -p victory-gpu --lib own_ -- --test-threads=1`: **206 passed, 0 failed, 5 ignored** at `583a01177` (before the G1-range test added at `0b5c54a0a`; the check at that head covers it). That is `own_state` (57 S3 + 3 pending), `own_wire` (6 item 1 + 18 feeds + 3 sources + 4 answers), `own_hook`, `own_count`, plus the unrelated `own_`-named tests the filter catches. With the G1-range test, feeds is 19.
- `cargo test -p victory-gpu --lib inplace_land -- --test-threads=1`: 274 passed, 3 failed — the three card-test variant builders that `bfed02242` left looking for the count pass's old `uint unused;` field (gate.rs / mix.rs / gap.rs; they fail on the string, before any card call). Inherited from the W4a line, not this stage; `tools/check-groups.json`'s `inplace` entry now names those three tests instead of matching every `inplace_land` test, so a new failure there is no longer masked.
- `python -I tools/check.py W/build-w4a-s4 --base 2f35691b6` at `5237fc41c` (the groups the whole branch's diff selects): unified_back 6/0; keep_left 0/0; shadow 87/0; inplace 284/3 (the 3 known); menu 152/0; replan 1/0; lock 119/0; smoke 329/0; firstread 0/0; card_steps 24/0; reuse 0/0; **NO NEW FAILURES** (log `check-logs\20261201-223032-build-w4a-s4.log`).
- `--groups inplace` again at `0b5c54a0a` (the G1-range test added after that run): inplace 285/3 (the same 3 known); **NO NEW FAILURES** (log `check-logs\20261201-223523-build-w4a-s4.log`).

Every fix and invariant has a test of the fixed kind and a control that must lose (CONDUCTOR step 7); where the control is a `cfg(test)` variant it is named `..._bad_variant` and drives the same code with the flaw.

## 7. What S4 does not prove, and what comes next

- No game and no card run was made. Every number of the discussion (window ms, hook wait ms, G1 / G2 / kernel would-waits, title period) is unmeasured; run G prints them.
- The host joins have no test that drives a real device (the device tests need a card): they are read against the code and covered at the model edges by `feeds.rs` with a forced scope.
- Owed to S5 / S6, in the order the design gives them: the entry settle and its wait, the file read / DirectStorage wrapper after its lock test, the real `stale` / `marker` results, P2-4's bar, and the re-plan fix the precondition names.
- S8 (canary) and S9 (one / eight) are NOT started: they need C1, run G, independent review of S3-S7 and the user's WT-A1 sign-off.
- Not checked here: real card behaviour, the sink's `fail()` path in a played run (E4 / E5 / E9 / E10 end a test run; P2-1 wants strike + drain + resync in a run the user plays — not built), and a second independent review of this diff (the review gate: no run that holds memory before it).

## 8. Sources

- Code graph (`graphify-code`, src-current): `explain` of `title_memory_changed`, `title_memory_remapping`, `relay_land`, `merge_under_writes`, `same_as_reference` (callers and callees, then checked line by line in the worktree, which is ~59 lines ahead). Notes graph (`graphify-notes`): the ZEROCOPY-Z1-STORES and MAX-FREEZE-LOCK-1 rows above; query "pending page stamped guarded" found the audit row only (API-NOTES-AUDIT-1).
- Kit graph (`graphify-kit`): fence completion / free with GPU work pending — SILENT on lock order; nothing new (item 1).
- Exa: not used for S4. The design and the refute were not silent on anything S4 needed; the one open question (the Windows mapping lock) is CODE and a MEASURED freeze shape, not a web fact. Said here because the standing rule asks a report that used no Exa to say why.