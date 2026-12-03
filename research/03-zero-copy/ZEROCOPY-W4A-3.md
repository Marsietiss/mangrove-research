# ZEROCOPY-W4A-3: build spec of the first in-place store (Opus, 2026-12-01)

Paper and code reading only: no build, cargo, game, card test. **NOT REFUTED YET** (one short refute of sections 2, 3 and 7 before S8). Replaces W4A-1 and W4A-2 for a builder; they stay as history.
Kit 10.0.26100.9661, own words, rule ids of `docs/contracts/`. Labels KIT / MEASURED / CODE (read) / EXA / DERIVED / DESIGN / GUESS.
Lines: plain = `2f35691b6`, `crates/victory-gpu/src/` (a bare number = host.rs). `w:` = `max/w4a` 5946d6621, `host/inplace_land/` (S0 ports it, so S1 and later find lines again by function name).
T = title memory. C = a copy's card side. H = its CPU side (`Shadow.data`). twin = the pass's reference on the card. X = a 64 KiB block of slot 1 (private, write-watched heap memory, one CPU address). n = a plan (one submission). Ticket = n's right to store X.

## 0. Verdict

**Buildable, one slice smaller than W4A-2.** S0-S7 store nothing in title memory. S8 stores into OUR canary block only. S9 stores into 1, then up to 8 title blocks. No speed is claimed (0 to +1.5 ms slower, GUESS).
**Not buildable safely, so left out:** (a) cancelling a pass already on the queue (A4); (b) putting a stale plan's rest by the CPU (A1); (c) blocks any file read or DirectStorage request ever targeted (section 1 row 5); (d) 256 lists (A3.3); (e) cards, drivers, CPUs not in the table (A5); (f) whole-dword stores and title waits (WT-A1): not signed off.
Never in a release: the level is a launch variable, not in the menu, not in a launcher; the release check fails if a launcher names it.

## 1. What the user signed off (board 16:54) and how it maps

Signed: for **one byte that the game's processor AND a shader both change**, the shader's may win **for up to about one frame**; where the title **was told early** that the card was done, a **later processor byte may be lost**. Bytes only one of them changed stay.

| # | Case | Covered? | What the design does |
|---|---|---|---|
| 1 | same byte, title store at t, pass at p, take < t < p, window at most about a frame | **yes** | the shader's stays (LD-A15 SILENT; our stricter "title wins if noticed" is given up for this byte only) |
| 2 | as 1, after an early frame event (origin / flip tick, GX-A21 / A25, broken today) | **yes, inside the same window only** | as 1, window rule A3.3 |
| 3 | the same over a longer window | **no** | at most 32 lists; NO at record when the oldest flight in the line is 2 or more frame tokens old; a ticket that still took 3 tokens = stop line |
| 4 | null-event wait that gives up and returns `E_NOTIMPL` (GX-A12 broken today) | **not relied on** (a refusal is not "told") | gate A3.1: it cannot return while a ticket issued before it is open |
| 5 | file read / DirectStorage into X (the kernel writes, not the processor) | **no** | X barred for the run at the call; a call that meets an open ticket waits for it first |
| 6 | another byte of the same dword, line or page | **no** | byte-exact store (LD-A14 duty) |
| 7 | our own CPU writes for the title's GPU copies (placed copies, list copies CP-A20, labels, read-backs, texture read-backs) | **no** | ordered: wait for the tickets, or NO before (A4) |
| 8 | free / decommit / protect / remap of X | **no** | hook waits for the tickets first (LD-A18) |
| 9 | title interlocked code against a shader atomic | **no** | `Rmw` is a hard filter (the class IS load-bearing for atomics) |

## 2. The six answers

**A1. E10 with two plans: no rest is ever put.** STALE (slot generation) cannot happen on a good path: a slot is released only when every ticket naming it is closed (A2). So STALE > 0 in n's results = a broken invariant of ours: `fail()` (1283) at the top of `relay_card_back` (9446), before H, notes or any telling of n. Nothing is fetched or put for it, so "n's rest lands over n+1's newer store" has no actor. Cost: that run ends; test runs only.
Test S6 `a_stale_rest_does_not_overwrite_a_newer_store`: two plans of X, n stale, n+1 stores byte b that n's rest names too; T[b] = n+1's, no put, n not told, fail seam hit. **Must fail** with the fetch-and-put of the rest.

**A2. E3 + E11: tickets are counted one by one and close themselves.**
- `Line` (4562) gets `own: Tickets { next: u64, open: BTreeSet<u64> }`. `newest() = next - 1`; `consumed() = first open - 1`, or `newest()` if none is open: a low-water mark, so a dropped ticket, also in the middle or with no later plan, raises it like a landed one.
- One `Ticket` (number) per PLAN that declares anything in scope, eager plans too; "a ticket of X" = that plan's decision for X. So `cpu_until(X)` = the highest number of a plan whose CPU landing may touch X, and it compares with `consumed()`. A synchronous plan (`flown` false) marks its ticket landed in `card_done` (9363) after `card_back` (10008), then drops it.
- `struct Ticket(u64)`: `Drop` locks `LINE`, removes itself, `LINE_LANDED.notify_all()`. Carried in `CardTake` (4316) -> `CardPlan` (3389) -> `Flight.card` (4540).
- The landing does not use `Drop`: `relay_land` (9832) moves the tickets out where `card_done` is called (9907) and closes them inside the line section 9940-9996 (beside `landed_items`, 9957), ahead of `notify_all` (9998): after the whole telling loop, and no waiter can miss it. The waiters look under that lock and have no deadline (`relay_wait`, `sender_wait` 6768, `relay_wait_unlocked`: CODE).
- A ticket is never dropped with `LINE`, `CARD_WORK` or `QUEUE_ORDER` held (order OWN -> LINE; LINE is a leaf). `card_record`'s early `return None` (8875, `work.as_mut()?`) is safe because `let CardTake {..} = take` is declared before the `CARD_WORK` guard and so drops after it: keep that order.
- Every wait of ours = `relay_wait_unlocked(WHY_OWN, |l| l.own.consumed() >= A)` (title threads, hooks), or `relay_wait(WHY_OWN, ..)` with the submission lock held (entry settle). **Never `wait_landed` (6825: it gives up).**
- A ticket dropped without being marked landed = ERROR line, its X's struck, counted `dropped`.

Tests S3: `a_dropped_take_wakes_a_free_hook` (no notify in `Drop`: hangs, time-out); `a_dropped_middle_ticket_does_not_hold_consumed_back` (consumed = last landed number: hangs); `consumed_rises_after_the_telling` (raised before the loop: a waiter sees a fence not set yet); `a_ticket_is_never_dropped_under_the_line_lock` (lock hook).

**A3. Told early (E6, frame events): what is gated.**
1. *Null-event wait.* CODE: `block_until` (fence.rs 150) settles without a deadline between its two stands, so every plan in the line at that settle is closed; what can still be open at the give-up is a plan released and taken during the second 250 ms. Gate in `set_event_on_completion`, between fence.rs 121 and 125, at level `canary` or above and `!met`: `host::own_wait_open()` = read `newest()`, wait `consumed >= newest`, look at the value again (`S_OK` if reached), else warn and give up as today. It lengthens only the title's own blocking fence wait, which GX-A12 lets end only at the value: nearer the contract, **not** WT-A1 (that rule is about title stores). Counted: give-ups, with open tickets, ms. Test S4 `a_title_write_after_a_given_up_wait_survives` (gate out: the store lands over it).
2. *Frame events.* Origin and flip are clock ticks (frame.rs 335; GX deviation V1). Nothing is told later or earlier than today. KIT GX-A21 / A22: the origin of N+P says frame N was shown, P = the period (3 in our logs); GX-A31b SILENT on memory reuse. DERIVED: with a window of at most 2 tokens no store of frame N is due when the title holds the token of N+3. So the window rule is the gate and nothing waits. Title period 1 or 2 (`set_interval`, frame.rs 108): level off. Test S3 `a_period_below_three_refuses_the_level`.
3. *Window rule.* `Flight` gets `frame: u64` = `frame::current()` (frame.rs 197) at its take. At record: `current() - frame` of the oldest Run in the line >= 2 -> NO for every ticket of n (`window`). No MAY while no origin wait ended in the last 500 ms (loading, menus: the counter stands still and cannot show the window). At LANDED: histogram 0 / 1 / 2 / 3+ of `current() - take frame`. The level drains if `late_most()` (4139) > 32, also when the menu raises it live. Tests S3 `an_old_flight_in_the_line_makes_no`, `no_ticket_while_the_frame_counter_stands`, `raising_the_list_cap_drains_the_level`.
4. Title reads after an early event see T earlier than today, never later (LD-A3).

**A4. A strike cannot cancel a queued pass: not built, said exactly.** A veto word read by the card was considered and rejected: the card may read it before the CPU raises it and store after, and the CPU learns which only at the fence, so no promise can rest on it. Rule: *a strike stops new tickets; a MAY not yet recorded becomes NO; a ticket that is YES stores.*

| Strike | What a pass already YES does | Why that is right |
|---|---|---|
| G1 saw a title write in X | stores its changed bytes | bytes only the title changed: untouched; same byte: section 1 row 1 |
| second card writer, new holder | stores before that writer's plan lands; later records NO | one queue, landings in order |
| our CPU write, label, read-back, query, texture read-back into X | may store | **the writer waits until `consumed >= newest`** (list copies: `late_blocked` 4718 / `blocked_by` 4902 wait on `Line.written`, which keeps X's declared range until the very section that closes the ticket), or its target is known before the next record and that plan is NO |
| file read / DirectStorage | stores before the read is issued | hook waits, X barred |
| free / decommit / protect / remap | stores before the call is forwarded | hook waits |
| canary undone, A2 / witness fault, window 3+, wrong note | up to 4 plans of X still store | **drain**: no new MAY, every X eager when its tickets close; ERROR; MAX stops the run |

Cap: at most **4 open tickets per X**, the fifth is NO. Tests S3 `a_strike_never_claims_to_cancel` (strike between YES and RAN: the pass's bytes are in T, H takes exactly the mask, no CPU put before LANDED, next ticket NO; an implementation that turns a YES into NO leaves H behind T: fails), `the_fifth_live_ticket_is_no`.

**A5. Canary floor, supported table, 60 s at every launch.**
- *Canary block:* 2 MiB of ours, made with the host heap's own call, opened like a part, in no registry, at no title address. Each in-place plan (or a canary-only plan) changes a pattern in its card buffer and stores 64 KiB through the same pass, list, queue and fence. Two CPU threads of **normal** priority write rising sequences into neighbour bytes, dwords and lines, each looking before its next store.
- *The floor is not a count of looks:* "in flight" is mostly queue time, so looks can be many and overlaps none. It is calibrated by a control with the failure's own shape, `plant=rmw`: load the 16 bytes around a changed dword from T and store all 16 in the same thread, as a read-modify-write card or driver would. 1 pass in 8 is planted during the launch canary, 1 per 20 s later. Also planted, named by address and plan: `wide`, `whole`, `nostore`, `cpu` (A6).
- *Launch canary (every launch, from the first 5 s at 1,000 or more draws):* 60 valid seconds (50 or more canary passes fenced in each), **at least 100 undone stores caught by `rmw` on at least 50 different plans**, each other plant caught once, 0 undone in real passes, real passes at least 5 x the planted. DERIVED: were real passes read-modify-write, 500 or more losses would be expected; 0 seen bounds it below 1 % of that (our block and traffic only). Not met in 180 s = the level stays at `canary` for the run.
- *While title blocks are IN:* each 20 s needs 10 valid seconds and 1 `rmw` caught, else VOID -> drain. Any undone store -> drain + ERROR. Floors may be raised after C1, never lowered.
- *Table* `supported.rs`: (vendor, device, subsystem, revision, driver = `Host::driver()`, CPU vendor / family / model / stepping, OS build). EXA: one driver version per package since WDDM 2.3. **Empty until C1 passes on that machine; the row's comment holds the sha of C1's log.** Refused with a line: not in the table; UMA adapter; Wine; R8_UINT without typed UAV store (queried, not assumed). A driver or Windows update misses the row: run C1 again. Only logged: board, ReBAR, ECC, memory clock (GUESS that they do not matter; the launch canary is the net).

Tests S2 `an_unknown_card_driver_pair_refuses_the_level`, `a_driver_update_refuses_the_level`; S7 `a_starved_canary_voids_the_run` (threads parked: must be VOID, not "0 undone"), `an_rmw_store_is_caught_by_the_canary` (compare off: fails), `no_title_ticket_before_sixty_valid_seconds`.

**A6. The proof line.** It trusts none of our counters but the kernel's write watch. MEASURED (PRIVATE-CARD row 3): it names 4,096 of 4,096 pages the CPU stored into and 0 of 256 pages a card store changed. So a CPU store by any path of ours or the title's names its 4 KiB page. `kernel_written` (watch.rs 679, the only `GetWriteWatch` call: code graph) has a hook at 735 (`wtaudit::watch_written`; w: `own_count::named` 686); `witness::named(&pages)` joins it. Once a second, for up to 16 pages of X's with **exactly one open ticket**:
1. At n's record, before its list goes: register the page; ask it with `writes_with(.., standing = false)` (watch.rs 1455: resets and notes as the base does); clear the page's flag; read the page into `S`. (A store before the read is in S; one after it is named by some later asking.)
2. At LANDED(n), before H, notes or any put: read it into `V`; ask again; read the flag.
3. Flag set -> `named`, excluded. Else per dword the mask says stored: `V == arena` and `V != S` -> **credited**; all three equal -> `no change`; else -> **`wrong`** (one open ticket, no CPU store: nothing else may differ).

Line: `witness: pages <n> named <n> credited <dwords> wrong <n> no change <n>`. **Proof = 1,000 or more credited in the run and wrong = 0.** Fewer = "not proven", said so. Blind on named (hot) pages and to overlapped reads (MEASURED: not named; those X are barred).
Must fail on the canary block: `nostore` (mask reported, nothing stored) and `cpu` (the card stores nothing; a plain memcpy of ours writes the arena's bytes) must both credit 0.
Tests S7: `a_cpu_put_through_another_path_counts_as_cpu`, a case each for `land::piece`, `lazy::land_range`, texture read-back, `copy_mapped`, `put_changed`, `Late::Write`, a non-temporal store, `fread` (flag ignored: credited, fails); `a_reported_store_that_never_happened_is_not_credited`; `a_pass_at_a_wrong_offset_is_wrong`; `the_witness_asking_hides_no_title_store` (reset without the journal note: a refresh misses a store).
The old random-page check for strays (64 pages every 5 s) stays as a hint only.

## 3. State, rules, exits

**X:** OUT (run) / BOUNCED (eager, may come back) / IN.
**Ticket:** MAY (in `card_gather` 8778 / `card_take` 8818, under the submission lock; slot lookup and ticket in one OWN section, w: own_hook.rs 415) -> YES / NO (`card_record` 8868) -> SENT -> FENCED (value reached and not the removed-device one) -> RAN (marker word in n's results = n's marker number: a u32 of its own, never 0, unique per plan, slot cleared at record; written by a plain dispatch behind the stores) -> LANDED -> CONSUMED (A2).
**MAY needs:** level on; launch canary done (title X); X in scope; part open and X asked twice since; class W4A of every declared writer ever; one holder ever (carded, PC memory, window, texture read-back); no CPU mark and no kernel read ever; the whole declared part of X compared, none of it lazy / never / attr / picked; piece edges on dword bounds; `cpu_until(X) <= consumed()`; under 4 open; stop flag clear; A3.3.
**YES needs, asked again at record:** all that still holds, same holder id, `flown`, not `window`, room for list + arena + marker + results, follow recorded, no two candidates sharing a dword (one layer only), no earlier NO of X still open. One NO makes every later ticket of X NO until it is consumed. Transient NO = BOUNCED; 3 in 10 s = eager for 10 s.
**Entry settle:** 1 per 10 s, 20 a run, prep thread, `submit` before 11342, `relay_wait(WHY_OWN)`, never with `CARD_WORK` or `QUEUE_ORDER`. No cycle: the sender (10335-10425) waits only for flights already on the queue and needs neither the submission lock nor a ticket (CODE).
**Entry twin = H, not C (new finding N1).** CODE: on the copy queue an eager fetch can bring bytes from the middle of a later flight (host/torn.rs head; `VICTORY_FETCH_CHECK` default 0) or be skipped (9660); T and H then differ from C with no compare flagging it. W4A-1's "refill the twin from C" would freeze that into T. So at entry H's 64 KiB go into the twin in the sync prelude, behind the sends; C against twin then repairs it. Test S5 `a_torn_eager_piece_is_repaired_at_entry` (twin from C: T keeps the torn byte).
**Store (form `exact`):** a dword with 4 changed bytes = one plain 32-bit store; a partly changed one = only its changed bytes, each through an R8_UINT typed view of the part. Runs of a line split over dispatches (w: store.rs). Never a load of T, never a byte equal to the twin.
**Arena:** in n's check list behind the close's UAV barrier: stored dwords and a 4-bit mask each into n's slice of a CPU-readable ring, given back at CONSUMED; sized before recording, no room = NO. (A live fetch of C or twin would race pass n+1: EXA undefined.)
**Landing step**, top of `relay_card_back` (9446), before any gather or early return, plan by plan: (0) STALE, marker -> `fail`; (1) witness; (2) notes from the STORED words, not from H's diff: `watch::landed_beside` (watch.rs 3384) and `Shadow::stored` (= `landed_ahead`, shadow.rs 7504, without its lazy test); (3) under `merging`: H := arena byte where the mask says stored, outside `dirty` / `sent.near` (must be empty there: `skip over a stored byte` = 0, else drain); (4) in-place pieces are left out of the flags gathered at 9475-9560, so `had`, torn, never, attr and jobs never see them. Then the eager flow, then `copy_back_done` (9887). `cpu_until`, stamps and ranges move only here.
**G1** (`merge_under_writes`, shadow.rs 5978, behind `stale.is_empty()`): a stale page in a block with an open ticket -> strike, return true; the caller (`settle_stale` 10660) waits on `writes_pending_in`, which ends at 9887, after H moved. **G2** (`same_as_reference`, shadow.rs 5730): None for such a block = Unknown = wait; asked at 10828 under the submission lock only (the `copied` lock is released before: CODE 5711-5717), which the relay never takes.

| # | Exit of n | T | H | Told | X after | Test (stage) |
|---|---|---|---|---|---|---|
| E1 | landed | stored at the pass | := arena by mask | as today, after | IN | `h_moves_by_the_stored_bytes_only` S6 |
| E2 | NO at record | eager lands after n's fence | eager | as today | BOUNCED / OUT | `a_refused_ticket_lands_by_the_cpu` S4 |
| E3 | take dropped, never recorded | - | same | - | struck, ERROR; the ticket closes itself | `a_dropped_take_wakes_a_free_hook` S3 |
| E4 | close / send / signal error | - | not moved | no | process ends (`fail` after 10412 / 11466, in the list branches of `card_record`) | `a_send_error_ends_the_run` S6 |
| E5 | device removed | unknown | not moved | no | process ends (late_helper, `relay_worker`, head of `relay_land`) | `a_removed_device_never_moves_h` S6 |
| E6 | null-event wait gives up | E1 | E1 | the give-up only after open tickets closed | same | `a_title_write_after_a_given_up_wait_survives` S4 |
| E7 | eager fetch memory missing (9660) | E1 | E1 (the arena is another buffer) | E1 | IN | `no_fetch_memory_still_moves_h` S6 |
| E8 | had / torn / never / attr / lazy | not reached by in-place pieces | - | - | - | `a_had_piece_is_not_taken_for_an_in_place_one` S6 |
| E9 | marker wrong | unknown | not moved | no | process ends | `the_marker_of_the_next_plan_never_satisfies_this_one` S6 |
| E10 | STALE > 0 | live groups stored | not moved | no | process ends (A1) | `a_stale_rest_does_not_overwrite_a_newer_store` S6 |
| E11 | free / decommit / protect / remap, ticket open | E1 first | E1 | - | OUT, part closed after `consumed >= newest` | hook tests + A2, S4 |
| E12 | title resets list / allocator | E1 (the lists are the flight's until 9914) | E1 | as today | IN | `a_reset_list_lands_like_any_other` S6 |
| E13 | held list, never released | no ticket exists | - | - | - | `a_held_list_holds_no_ticket` S3 |
| E14 | process exits, tickets open | may be new | not asked again | nothing owed (LD-A3); kernel reads take T, not H (LD-A27) | - | review item S8 |
| E15 | strike with YES out | stores | by mask | as today | OUT when closed | `a_strike_never_claims_to_cancel` S3 |
| E16 | drain | open ones E1 | E1 | as today | eager for the run | `a_drain_ends_with_every_block_eager_and_h_equal_t` S4 |

A piece over two blocks cannot be (land.rs 466); asserted: `a_piece_across_two_blocks_is_split_at_the_in_place_edge` S6. One block, one landing thread (`land::jobs` 502 cuts only at a block's end): `one_block_one_landing_thread` S6. A batch with n in place and m eager of one X: `a_landing_of_both_kinds_is_the_eager_one` S6.
**Model test S3** (random take / record / send / fence / land / close / bounce / strike / label / copy / free / drop / give-up; 3 blocks, 4 plans), after each step: I1 no CPU put of X while a ticket of X is YES and not LANDED; I2 at CONSUMED of the last ticket H = T but for bytes the title wrote after; I3 no waiter sleeps while its predicate holds; I4 no ticket issued before a give-up is open after it; I5 at most 4 open. One mutation each that must fail: put during YES; H at record; no notify; gate out; cap out.

## 4. Level and preconditions

`VICTORY_INPLACE_PRIVATE` = `0` (default) / `count` / `gates` (all bookkeeping, every decision NO, no wait taken, "would wait" counted) / `canary` / `one` / `eight`. Until S8 `canary` and up are refused; until S9 `one`, `eight`. `0` = byte-identical: `the_landing_at_0_is_the_bases` (same scripted lists through base and branch, T, H and order of puts equal; a moved put fails), S4 and S6.
`canary` and up need, else one line and level 0: `late`, `relay`, `relay_exact`, `relay_copy`; `late_most() <= 32`; `VICTORY_SETTLE_ROOM` 0; lazy landing off; `WC_NO_BACK` unset; `UNIFIED_BACK` 0; flight capture 0; `REPLAN_ASK` / `TAKE` 1 (89a83c2fc; not in 2f35691b6: S0 takes it in); not Wine; title period >= 3; the table row; > 2 GB RAM free. One 64 MiB part, the densest by S1's count. Live hold = drain.

## 5. Contract map (ids read in docs/contracts)

| Rule | What the design does | Standing | Must-fail test |
|---|---|---|---|
| LD-A1, LD-A14 (duty), LD-A16 | T gets only bytes the card changed, byte by byte | kept; that a PC card does so has no source: C1 + canary (A5) | `an_exact_store_changes_only_the_changed_bytes` S5 (form whole) |
| LD-A2, GX-A12 (told after landing) | stores in n's list ahead of n's fence, telling unchanged | kept | `the_title_reads_the_stores_once_the_fence_is_told` S6 (pass behind the fence) |
| LD-A3 | bytes may show early | kept | `contract_ld_03` S6 |
| LD-A13 | not used | - | - |
| LD-A15 | same byte by both: section 1 rows 1-2 | SILENT, **signed off 12-01**; own stricter rule given up there | `both_write_one_byte_ends_on_one_of_the_two`, `a_title_byte_beside_a_stored_byte_survives` S5 |
| LD-A17, GX-A5 / A6 (SILENT), GX-A10 | one queue, own arena per plan, UAV barriers | ours stricter | `two_plans_store_in_plan_order` S5 (barrier out) |
| LD-A18, MEM-A5 / A9 / A10 | hooks wait for tickets, then the call goes | kept | w: hook tests S4 |
| LD-A7 -> GX-A12 (null wait) | gives up later than today, never with an open ticket | broken today, narrower | A3.1 |
| GX-A21, A22, A25, A31b | ticks as today; window rule | broken / SILENT today, not widened | A3.2-3 |
| GX-A17, CP-A25 | tickets at the take inside submit; held lists hold none | kept with the REPLAN fix | `a_title_write_while_the_list_is_held_is_read_and_survives` S4 (take before release) |
| CP-A20 | list copies wait for X's declared range, which ends with the ticket | kept | `a_cpu_run_copy_waits_for_the_in_place_flight_then_bounces` S4 (range let go at 9887: fails) |
| LD-A27, WT-A20, A23 | kernel writes: bar + wait; kernel reads of T see T | kept for hle files.rs 698, 736 and dstorage.rs 2339-2370; other routes unproven (import parse owed) | `a_file_read_into_an_in_place_block` S4 |
| MEM-A11, A14, A16, A26, A33 | no protection or query change; one CPU address; T always holds the bytes | kept | `the_query_is_equal_with_a_part_open` S5 |
| WT-A1 | no title store waits or faults | untouched | `a_title_store_into_an_in_place_block_never_waits` S6 (card stopped) |
| own scope | uncached, `Rmw`, narrow, unknown: never | DESIGN | `an_atomic_program_is_never_w4a`, `uncached_is_never_in_scope` S1 |

## 6. Stages (one commit each; sizes GUESS, code + tests)

| Stage | What, files, functions | Size | First tests |
|---|---|---|---|
| **S0** (running) | port `max/w4a` onto 2f35691b6, plus the REPLAN fix | merge | level 0 = base |
| **S1** (running) | `Class::Rmw` (w: writer.rs `view_unit`, tests 421-424 rewritten), straddle test, recount, print of single-writer share and stored bytes per X | 450 | `an_atomic_program_is_never_w4a`, `the_straddle_mark_separates_aligned_from_straddling_data`, `a_program_that_changes_its_descriptor_is_never_w4a` |
| **C1** (build-c1, MAX runs it, no game) | as written, **plus `plant=rmw`** (must lose; it has `whole`, `wide`, `omit`) and the A5 tuple printed | +60 | `card_c1_safety`: rmw not caught = fail |
| **S2** | `supported.rs`; level and preconditions (w: own.rs `level_of`); CPU id, OS build | 250 | A5 table tests |
| **S3** | `own_state.rs`: `Tickets` in `Line` (4562), `Ticket`, blocks, window, cap, strikes; `Flight.frame`; fields in `CardTake` / `CardPlan`; no behaviour; model test | 800 | A2, A3.2-3, A4, model |
| **S4** | gates: G1, G2, entry settle; strikes from `declared_writes` 8241, read-backs 8323, texture ranges (`readback_ranges` in `submit`), `Late::Write` targets, place copies; fence.rs 121-125; w: own_hook.rs `Fence` on `Tickets` (replaces `NoLease` 309); kernel hooks = a wrapper for the lib.rs 222 export and the head of `kernel_writing` (watch.rs 5618), **not inside `writing` (5576): `landing` (3350) calls it on the relay thread, which would wait for itself**; drain | 600 | A3.1, E2, E11, E16; `a_gate_wait_holds_no_lock_the_relay_wants` (entry settle and dstorage callers in it); `the_relay_never_waits_for_a_ticket` (hook moved into `writing`: hangs) |
| **S5** | one part (w: slots.rs key for private, inplace.rs `place_part`); pass `exact` + marker + arena + twin from H (w: store.rs, inplace_land.rs `plan` 1521); no level reaches it | 950 | exact, order, entry; race on `Var::Host` with the `rmw` control |
| **S6** | decision in `card_record` 8868, store pass behind the compare in `record_check` (9127, before `list.Close`), landing step, skip of in-place pieces; driven by tests only | 700 | E1, E4-E10, E12 |
| **S7** | canary block, threads, plants; witness (watch.rs 735); A2 (every 5 s at a settle: C of each IN block against T on pages not named); lines; stop flag | 650 | A5, A6, `every_stop_counter_fires` |
| **S8** | `canary` allowed: one line | 20 | after C1, run G, independent review of S3-S7, refute of this file, MAX's read |
| **S9** | `one`, `eight` allowed: one line | 20 | after run M1 |

About 4,500 lines with tests. S2 and S3 beside each other after S1, the rest in line.

## 7. First game runs

All: exp2 base with the REPLAN fix, Series S, **32 lists**, copied save, GAME-LOCK, recorder, at most 10 min, the user's eyes; MAX's Monitor writes STOP-RUN on `inplace ERROR`. Once a second: IN / BOUNCED / OUT by reason; MAY / YES / NO; open tickets; window 0/1/2/3+; G1 / G2 / entry / give-up / kernel waits (count, ms); stored dwords and bytes (from the results); CPU puts into IN blocks; pass ms; canary line; witness line.

| Run | Level | Question | Go on |
|---|---|---|---|
| **G** | `gates` | window, would-wait, title pages a second in eligible X, kernel reads, give-ups, title period | window 3+ = 0, 2 at most 1 in 1,000 tickets; would-wait <= 1 ms a frame over 120 s; 1 or more eligible blocks |
| **M1** | `canary`, 0 title blocks | floor met, plants caught, 0 undone, scene and a drive | all clean |
| **M2** | `one` | the eligible block with most stored bytes; hold switch ABAB x3 at matched draws, a level-0 launch before and after | proof line, A2 wrong 0, picture clean |
| **M3** | `eight` | same | same |

**Stop lines (drain + ERROR + STOP-RUN):** canary undone; witness `wrong`; A2 wrong; CPU put into an IN block; `skip over a stored byte`; stored but not noted; relay or label write into an IN block; window 3+; error 87 of ours; dropped ticket; waits (G1 + G2 + entry + kernel + give-up) > 5 a second for 3 s after the first 30 s, or > 1 ms a frame; pass > 1.5 ms; free RAM < 1.5 GB. **VOID:** a plant not reported in its plan by address; canary floor not met; under 1,000 credited dwords in M2 / M3 ("no proof"). **Process end:** E4, E5, E9, E10.
A clean M3 says: the card stored bytes of up to 8 blocks in title memory, in one scene, on one machine. Not: a gain, other cards, 256 lists, long play.

## 8. Left, not checked, for the next refuter

For the user: nothing new for S0-S8. Before S9, told plainly: rows 3-9 of section 1 are gated, not signed; E9 / E10 end a test run; a give-up of a null-event wait can take longer. Whether `eight` is worth it: after C1's price of byte stores.
Not checked: real card behaviour; locks the DirectStorage callers (2339-2370) hold at the hook (S4's lock test decides; if the relay wants one, the range is barred at request enqueue instead); kernel-write routes without a hook (GUESS none into GPU-written blocks); the period 3 (project log, printed in run G); cost of the two canary threads (M1 against level 0); line drift from S0; store.rs line by line.
Attack please: the low-water mark when a strike and a drop meet; A6 step 1 (flag cleared between an asking and the read); A3.2's DERIVED claim; entry twin from H in a plan that also sends title bytes into X; whether `rmw` is a fair stand-in for a driver's read-modify-write.

## 9. Sources

- Code graph (`graphify explain`, src-current; its lines are up to about 25 off, all re-read with git show at 2f35691b6): `fence.rs::block_until`, `::set_event_on_completion`, `host.rs::settle_for_fence`, `::card_record`, `watch.rs::kernel_written` (callers `writes_with`, `ask_rest`, `ask_run`: one kernel call, carries A6), `::writes_with`, `::kernel_writing`, `frame.rs::wait`, `shadow.rs::merge_under_writes`, `::copy_back_done`. Read: host.rs 4139-4200, 4296-4660, 4718, 4902, 5003-5040, 6475-6960, 8775-9420, 9440-10000, 10335-10500, 10660-10720, 11030-11500; shadow.rs 5700-5770, 5960-6060, 7300-7400, 7495-7525; land.rs 460-530, 665-833; watch.rs 660-740, 1285-1320, 1405-1535, 3335-3475, 5570-5740; frame.rs 95-125, 190-200, 325-370; hle files.rs, dstorage.rs; torn.rs head; w: own_hook.rs, own_count.rs, store.rs head; build-c1 c1.rs heads (uncommitted).
- Kit graph: two queries (null-event fence wait; frame-origin wait and reuse of per-frame memory): the two reference pages found, nothing beyond GX-A12 / A21 / A22; reuse on frame events SILENT (GX-A31b).
- Notes graph: one query, nothing new. Overlapped reads unnamed: ZEROCOPY-R4-CONTRACT K1 (grep).
- Exa (two searches, words only): write watch = per-page dirty bits, reset with the read in one call (as the base does); one driver version per package; typed UAV support queried per format. Nothing on a card's byte store racing a CPU.
- Board 16:28-16:58; contracts LD / GX; PRIVATE-CARD rows 3 and 5.
