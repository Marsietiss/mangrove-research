# ZEROCOPY-W4A-2: W4A-1 revised after REFUTE-A and REFUTE-B (Opus, 2026-12-01)

Paper and code reading only (no build, cargo, game, card test). **NOT REFUTED YET.** Replaces in ZEROCOPY-W4A-1.md: section 0, the contract rows named in section 1 here, 2.10, 2.15, 2.18-2.23, sections 3 and 4. The rest of W4A-1 stands.
Kit 10.0.26100.9661, own words, rule ids of `docs/contracts/`. Labels KIT / MEASURED / DERIVED (arithmetic on MEASURED) / CODE (read) / EXA / DESIGN / GUESS.
Plain line numbers = base `2f35691b6`, `crates/victory-gpu/src/`. `w:` = `max/w4a` 5946d6621. `b:` = `max/byte-store` 272ab80f4. "Log" = run 20261201-050535, last second (one scene, standing still, 32 lists).
T = title memory. C = a copy's card side. H = its CPU side. twin = the pass's reference on the card. X = a 64 KiB block of slot 1. n = a plan (one submission).

## 0. Verdict: BUILD S0-S3 (store nothing) AND CARD TEST C1; the storing commit (S7) only after C1, a count run of the gates and a second refute

1. **The store becomes byte-exact (form `exact`).** A dword whose four bytes all differ from the twin: one plain 32-bit store. A partly changed dword: only its changed bytes, through an R8 typed view. T then gets only bytes the card changed by value, as today's landing does, earlier. So **no new SILENT case is opened** (one sub-case of an old one turns the other way: section 4, same byte by both), and the writer class (atomics, descriptor views, alignment, straddle mark) **stops carrying safety**: a wrong class cannot overwrite a title byte the card did not change. The class stays as a filter. The whole-dword form (`whole`, W4A-1's) stays as a second form behind the user's answer (section 4).
2. **The price is card time, and it is not known.** MEASURED (log) a frame in W4A: 545,177 whole dwords and **446,936 partly changed ones (45 %), 1.17 MB of single bytes**. Two MEASURED prices pull apart: 18.5 ns a lone byte (262,144 = 4.84 ms, board 04:13) gives DERIVED 21 ms for all of W4A; a line with 8 separate runs in one pass costs 339-430 ns (PRIVATE-CARD 5.2) and byte holes make runs, about 62,000 lines = DERIVED up to 25 ms. Clustering and the run split may cut it a lot (GUESS). **If C1 is dear, `exact` serves only a handful of blocks and the volume needs `whole` and the user.** That is the honest fork.
3. **Every exit of a plan is in one table (section 3).** After the plan is sent there are three ends: landed (H moves by exactly the bytes the pass reports stored), a stale slot (same, plus a strike, a counted error), or the process ends. This meets A's P1-2 and B's P0-1 together.
4. **Three points where the refutes do not match the code** (CODE; each was worth asking). (a) B's "given up" is not an exit: fence.rs 108-127 gives up the TITLE'S WAIT; the flight stays in the line and lands later. (b) A P1-3's "flight capture replay": the capture is a copy of pieces made at a flight's end (host.rs 9480-9520); no list of ours is sent twice. (c) B's lost wake-up names LINE_MOVED; the waits stand on LINE_LANDED (6747, 6775, 6794), notified with `notify_all` at 9998.
5. **Speed: none; the first slice is 0 to about 1.5 ms slower** (section 6).

## 1. Contract map: rows that change

| Rule | What the design does now | Standing | Test (must fail) |
|---|---|---|---|
| LD-A1, LD-A14 duty (only bytes proven changed) | exact bytes, every class | kept | `an_exact_store_changes_only_the_changed_bytes` (form `whole`) |
| LD-A13 | **not used** by `exact`. `whole` needs it; its text is the by-address store, views are SILENT (EXA only) | not leaned on | `contract_ld_13`, for `whole` |
| LD-A15 (SILENT, same byte **or a byte of the same dword or line**) | same byte by both: either value (A15's freedom); our stricter "title wins when a later take noticed it" is **given up for that byte** (section 4). Another byte of the dword or line: the title's stays (our duty A15) | SILENT; **set of outcomes not widened, one sub-case shifts** | `a_title_byte_beside_a_stored_byte_survives`, `a_title_store_beside_a_card_store_survives` |
| LD-A2 / LD-A3, CP-A20 (**replace W4A-1's LD-A23 row**) | placed host textures over X are told by the note. LD-A23 is the swizzle layout of written textures: not used; a texture read-back target strikes X | kept | `a_host_texture_over_an_in_place_block_is_refreshed` |
| our own scope rule (**replaces the LD-A8 row**) | no uncached byte is ever a candidate. LD-A8 is about prompt fence words | DESIGN | `uncached_is_never_in_scope` |
| cite the owner, not the REF | LD-A7 -> GX-A12; LD-A11 -> MEM-A26; LD-A16 -> CP-A25 and CP-A2 (SILENT); LD-A17 -> GX-A5, GX-A6 (SILENT); LD-A18 -> GX-A10; CP-A1 -> GX-A17; CP-A14 -> LD-A1 | - | - |
| CP-A25 | the take is inside the submit call. Hole in OUR tree: after a re-plan the watch is not asked again (board 4n, 14:08: 2 of 85 lines stale at 32 lists, 36 of 37 at 256). `exact` stores no byte the card did not change, so a stale byte of C does not reach T; `whole` would put it back where a shader loads and stores a dword | `exact` kept; `whole` only with REPLAN_ASK / TAKE on | `a_stale_byte_in_the_copy_is_not_stored` (`whole`) |
| GX-A5, A6 | one host queue, UAV barriers of ours; a write by another queue strikes X (A P2) | ours stricter | `a_copy_queue_write_into_an_in_place_block_strikes_it` |
| MEM-A26, MEM-A11 | no change in map, protection or query | kept | W4A-1 |
| LD-A7 / GX-A12 (null-event wait gives up), GX-A21 / A22 / A25, A31b (frame events early) | broken / SILENT today; unchanged, not widened | open | `contract_ld_07` |

## 2. Every P0 and P1, answered (stages: section 5)

**A P0-1 atomics.** `Class::Rmw` for every `buffer_atomic_*` incl. `_x2`, never a candidate; w: writer/tests.rs 421-424 is **rewritten**. 3.96 MB a frame is an upper bound until the recount (running on max/w4a-slice). Test `an_atomic_program_is_never_w4a` (fails today). **S1.** Under `exact` a wrong class changes nothing T could not hold today.

**A P0-2 the audit must see a title store undone.**
1. *Card test on our own memory, through the real pass (C1, S4).* Memory made as the host makes the title's heap (`Var::Host`), opened as a part. CPU threads write rising sequences at -4 / +4, -1 / +1, elsewhere in the 32 and 64 byte line, and in the other bytes of stored dwords: plain 1, 2, 4, 8, 32-byte stores and one non-temporal writer. Each looks before its next store; a value that went back = undone. Denominator: looks made while a dispatch was in flight. `a_title_store_beside_a_card_store_survives`, `a_title_byte_beside_a_stored_byte_survives`: 0 undone. **Controls that must lose:** `plant=wide` (a 16-byte store with old neighbours), `plant=whole` with a canary inside the dword, and the plain CPU piece copy. `the_planted_clobber_is_caught` fails with the compare off. Never the dense masked CAS (hung the card twice, board 06:28).
2. *In the game on memory of OURS: the canary block (S6).* 2 MiB allocated with the same flags, opened the same way, in no registry, at no title address. Each in-place plan has one extra 64 KiB candidate: a small dispatch changes a pattern in its card buffer, then the SAME pass, indirect dispatch, list, queue and fence store it under the game's load; two low-priority threads run the writers on it. Every 20 s one plan runs `plant=wide`; a plant not reported within its plan, **by address and plan**, makes the run VOID. `the_in_game_canary_is_not_title_memory`.
3. *On title memory, read-only: what is possible.* **Can show** a stray card store (A3): 64 random pages of the open part outside in-place blocks, checksummed every 5 s; changed without being named by the write watch and without a landing of ours = ERROR, STOP-RUN (MEASURED, PRIVATE-CARD row 3: CPU stores named 4,096 of 4,096, card stores named 0); pages under a file read are only counted (overlapped reads are not named, R4 K1). `a_stray_card_store_is_named_by_A3`. **Can hint:** rate of pages "named, but nothing differs", in-place against eager blocks; a higher in-place rate means stop and look. **Cannot show** an undone title store: T equals C whether the title never wrote or its write was lost. No thread of ours writes a title byte, so A's canary in title dwords is refused. **The claim rests on layers 1 and 2.**
4. *What exists, and what it does not cover.* b: bytes.rs 8623ecfd2 (board 04:13, 04:17): R8 stores, 18 cases at 1e9, 0 undone, 4.50e9 looked at, write-combined and cached; 272ab80f4 on `Var::Host` (board 06:28): 0 lost in 3.06e9 + 1.17e9 + 3.21e9, controls lose; PRIVATE-CARD 5.1 (mix.rs): plain dword stores beside dword and byte writers, `Var::Host`, 1.20e9, 0 undone; [#4515](https://github.com/trustno1-coder/VIctory-NVIDIA/discussions/4515): owned-dword plain stores, five cards (ours and THEIRS), control "F" caught. Condrace (board 05:01) shows load-compare-store loses. **None covers:** store.rs itself on private memory (its race rig is a section: w: store/tests.rs 941-1022); plain and byte stores of one pass in one line; clustered bytes (race and cost); game load and other queues; non-temporal neighbours of a byte store; `exact` on any card but the 5080. C1 and the canary block close all but the last; **the level refuses on another card until the canary block has run clean for 60 s on it.**
EXA: PCIe byte enables name the written bytes; a secondary page says partial writes are merged in the host's cache hierarchy. That a merge cannot lose a CPU store made at that instant: GUESS, tested by layer 1. A's S-C is `plant=wide`.

**A P1-1 sign-off, same-dword window.** Section 4.
**A P1-2, B P0-1 H on exits.** Section 3.
**A P1-3 executed twice.** Not a path (0.4b); a title list executed twice is two submissions, two tickets. Tests `the_same_title_list_twice_is_two_tickets` (one ticket per list: fails), `a_pass_list_is_sent_once` (returned to its pool before `card_done` 9363: fails). **S2, S5.**
**A P1-4 descriptor views.** Load-bearing only for `whole`. `a_program_that_changes_its_descriptor_is_never_w4a` (translator refusal off), and the swizzle / add_tid check in `victory_shader::resource`. **S1**; blocks `whole`.
**A P1-5 copy().** The mark is raised at record and the CPU copy runs in `submit` before the plan of that submission is taken; it waits for flights that write what it touches as today (contract map CP-A20; **that wait was not re-read by line here, refuter question**), after which no in-place plan of X is in the air. X is bounced. `a_cpu_run_copy_waits_for_the_in_place_flight_then_bounces` (mark raised when the copy runs: an older pass stores over it) and the placed form of 2.15. **S3.** Placed copies happen 15 a frame, 0.023 MB (MEASURED): not a candidate block anyway if marked.

**B evidence.** Run averages beside every number: put 1.84 MB, W4A-only-straddle 0.42 MB a frame. The 140 blocks: how many have one writer is S1's print. Title writes there: DERIVED from the log, the pull rule A counts 45 pages a frame in 88 blocks, B 53 in all 761: at most 8 a frame in the other 673, which hold the 140, if the marks mean what they say. The straddle mark gets its own test `the_straddle_mark_separates_aligned_from_straddling_data` (threshold 1e-3; synthetic both ways). **S1.**

**B P1-1 torn twin fetch.** The relay reads neither C nor the twin for an in-place piece. **Arena:** in the plan's own list, behind the pass's close and its UAV barrier, the pass copies what it stored and a 4-bit mask per dword into a slice of a CPU-readable ring that belongs to n until n is consumed. n's fence orders it; pass n+1 cannot be in it (EXA: reading what another queue writes is undefined, so the old twin fetch did need this). Sized before recording; no room = NO for this plan (bounce). `pass_n_plus_one_stalled_does_not_reach_the_arena` (sleep in pass n+1 with its value present: H must hold n's). Cost section 6. **S5.**

**B P1-2 wake-up, settle, transient strike.** `consumed` is raised inside the line-lock section of 9940, after the telling loop (so the flight's late writes are done; closes R2 P1-8's gap) and before `notify_all` (9998). A waiter checks its predicate with that lock held, so it cannot miss the raise. Entry settle: prep thread, in `submit` before `card_take`, through `relay_wait(WHY_OWN, ..)`, submission lock held as `settle` does, never CARD_WORK (the sender holds that: 8822, 8876); budget one per 10 s, 20 a run. **The decision is split:** a ticket `MAY` is given at the take (submission lock, queue order) and becomes YES or NO at record (CARD_WORK); the YES rule (`cpu_until(X) <= consumed`) is asked **again at record**, so a raise in between makes NO, and one NO makes every later ticket NO until it is consumed. Gates count MAY as in the air, so a plan the sender has not recorded yet is not missed. NO for a transient reason = **bounce** (X is eager again, may come back); three bounces in 10 s = out for 10 s. **Strike for the run only** for: second writer, class worse, remap / backing call, label / read-back target, STALE, audit, canary or relay-net hit. Tests `a_cpu_landing_raised_between_settle_and_record_does_not_strike_for_good`, `consumed_wakes_a_waiter` (raise before the lock, or without the notify: hangs, test timeout), `the_entry_settle_holds_no_card_work` (lock-order hook), `a_no_makes_every_later_ticket_no_until_consumed`. **S2, S3.**

**B P1-3 two landing threads.** CODE: `land::jobs` (land.rs 502) cuts only at a block's end; batches run one after another on the relay thread; in-place pieces are handled before any job. Assert in `piece_at`; `one_block_one_landing_thread` (cut by bytes: fails). **S5.**

**B P2 and section 4.** Own-state and slot locks are leaves after `merging`, never held at a wait; entry settle added to `a_gate_wait_holds_no_lock_the_relay_wants` (S3). `at_0` call counters are not enough: `the_landing_at_0_is_the_bases`, same scripted lists through base and branch, T, H and order of puts byte for byte (S3 and S5; a moved put fails). Planted errors: left-out dword, wrong address, old value, wide; the report names the same address (S6).

## 3. The exit state machine

**Block X:** OUT (struck for the run) / EAGER / IN (a ticket live). **Ticket:** MAY (take) -> YES / NO (record) -> SENT (pass list on the queue, ahead of n's signal) -> FENCED (value reached and not the device-removed one) -> RAN (the pass's marker word in n's results = n, written by a plain dispatch, not an indirect one, and the totals arrived) -> LANDED -> CONSUMED.
EAGER -> IN only when, at the take: one writer, no CPU mark, quiet, part open, `cpu_until(X) <= consumed`. IN -> EAGER when the last ticket is consumed. IN -> OUT on a strike, same drain: a CPU put of X only after the last live ticket is consumed.

**H, notes and ranges move only at LANDED, in one step at the top of `relay_card_back`, after `fenced` and RAN, before any gather or early return** (so 9540 `had`, 9641, 9667 and the torn / never / attr filters never see an in-place piece): (1) notes from the STORED words; (2) under `merging`: H := arena byte, only where the mask says stored, outside `dirty` / `sent.near` (these should be empty there, because G1 waits: `skip over a stored byte` must be 0); (3) then the old flow for eager pieces; (4) `consumed` raised in the 9940 section.

| # | Exit of n | T | twin | H | notes / ranges | X after | Test (stage) |
|---|---|---|---|---|---|---|---|
| E1 | executed, landed | new at the pass | new | := arena, masked | note at the fence, before `copy_back_done` 9887 | IN | `h_moves_by_the_stored_bytes_only` S5 |
| E2 | NO at record (no list, no room, raised, second writer, not flown) | eager lands | if its follow did not run: `whole` mark, refilled at the next entry | by the eager landing | eager's | bounced or OUT | `a_refused_ticket_lands_by_the_cpu` S3 |
| E3 | taken, never recorded | none by us | none | unchanged | ticket closed at consumption, ERROR | EAGER | `a_dropped_take_closes_its_ticket` S2 |
| E4 | close, send or signal error | - | - | not moved | none, not told | process ends (CODE `fail`: 9222, 9317, 10421, 11476) | `a_send_error_ends_the_run` S5 |
| E5 | device removed | unknown | unknown | **not moved** | none, not told | process ends before landing (CODE 9850, 6665; fence value all ones is not "reached") | `a_removed_device_never_moves_h` S5 |
| E6 | title's null-event wait gives up (fence.rs 108-127) | as it is | as it is | old until landing | later, as E1; told late as today (GX-A12, open) | no change, plan still in the line | `a_given_up_wait_still_lands` S5 |
| E7 | eager fetch buffer missing (9641-9680: today "not fatal: stays as it was") | new | new | := arena (a different buffer) | as E1 | eager pieces as today | `no_fetch_memory_still_moves_h` S5 |
| E8 | `had`, torn, never, attr, lazy | not reached: lazy / never / attr copies are not eligible, in-place pieces are not in `pieces` | - | - | - | - | `a_had_piece_is_not_taken_for_an_in_place_one` S5 |
| E9 | fence reached, marker wrong: the pass did not run | unknown | unknown | **not moved** | none | `fail()`, names the plan | `a_pass_that_did_not_run_never_moves_h` S5 |
| E10 | STALE > 0 (slot generation) | stored by the live groups | left for that candidate (store.rs close) | masked bytes only | for stored bytes | global stop of new MAY, X OUT; the rest fetched from C and put by the CPU; parts are never reopened, so no later ticket is YES there | `a_stale_slot_lands_what_it_did_store_and_the_cpu_the_rest` S5 |
| E11 | free / decommit / protect with a live ticket | hook waits for `consumed >= A` (W4a), then E1 | - | - | - | OUT, part closed | W4a tests S3 |
| E12 | title's list or allocator reset | E1: the host lists belong to the flight until landed (9914) | - | - | - | - | `a_reset_list_lands_like_any_other` S5 |
| E13 | held list never released | no ticket | - | - | - | - | `a_held_list_holds_no_ticket` S2 |
| E14 | process exit, tickets live | may be new | - | never asked again | none | GUESS that no save is written from H: the built-diff review checks | review item |
| E15 | torn piece | not possible in place (own arena); eager as today | - | - | - | - | `pass_n_plus_one_stalled_...` S5 |

Reading: "H := twin only for a plan known to have executed" = FENCED and RAN (E1, E6, E7, masked part of E10). "H := twin or strike on every exit" = before SENT, T and H are untouched (E2, E3); after SENT, E1 or E10 or the process ends. Nothing between. **Cost of E9 as `fail()`:** a run that is not user's-game grade; only a legal zero-work plan can reach it, hence the marker is a plain dispatch. S1 belongs to level `store` (later, own refute). S2 stays answered by G1 / G2.

Model test (S2): random schedules of take / record / send / fence / land / consume / bounce / label / copy / free, three blocks, four plans; after every step: (I1) T of X is written by one kind at a time; (I2) at CONSUMED of the last ticket H = T except bytes the title wrote after; (I3) no waiter sleeps while `consumed` satisfies it; (I4) a put of X never lies inside a live ticket. Mutation per invariant that must fail: H moved at record; no notify; a NO put during a YES; MAY with no weight in the gates.

## 4. The same-dword window and the user's question

**`exact` (first form).** Byte b of dword D, title store at t, pass at p. (1) The shaders changed b: T ends with the shader's byte if t < p, the title's if t > p. Today (CODE shadow.rs 7330-7345, `dirty` / `sent.near`): the shader's if no take noticed the title's store before the landing; **the title's if a later take did** (the landing leaves those bytes out). So both values occur today; with `exact` the second case becomes the shader's when t < p. That is inside A15's freedom (both wrote the byte: either value) and at p instead of the landing the window is shorter, but "title wins" is our own stricter rule and this is a place where we stop keeping it. (2) The shaders did not change b by value: the title's byte stays, as today. **By the contract no sign-off is needed; because a rule of ours is loosened on a SILENT row, MAX confirms it once with the user's standing rule in hand, before S7.** MEASURED exposure: title bytes merged under flights 0 over run 050535 (one still scene, so no proof). Run G prints title-named pages in eligible blocks under a live MAY; test `both_write_one_byte_ends_on_one_of_the_two` (a torn or third value fails).

**`whole` (needs the user).** Exact wording of what the title could meet: *a 4-byte number the shader stored whole, where one byte happens to keep its old value, and the game's processor writes that byte between our take and our store: the processor's byte is replaced by the shader's.* Today we keep the processor's. Argument that the console could end there (DERIVED, not KIT): nothing tells the title that the shader ran before the tell, and [take, p] lies inside [submit call, tell]; LD-A13's freedom (docs/contracts/LD.md A13) says partly changed by value is not a partial write when all writers store whole aligned words. **Holes:** LD-A13 text is by-address only (views SILENT); frame events told early by us (GX-A21 / A22 / A25, A31b); the re-plan hole can put a stale byte back (CP-A25, not SILENT); and the console has the race for nanoseconds, we for a frame, so "legal" is not "rare". CLAUDE.md: a SILENT rule used title-visibly needs the sign-off: **yes, needed for `whole`.**
**Smaller classes asked for:** *fully changed dwords only*: avoids the question but leaves a second lander for the rest, and a later whole store then meets an older CPU put (R5's death); usable only as `exact`'s plain half. *Not stored in by the title for N frames*: changes how often, not whether; a cost filter only (the quiet rule). *One writer, no CPU reader*: about readers and card writers, the case is a CPU store: does not avoid it. ***`exact`* avoids the new case.**
**The sentence, only if `whole` is wanted:** "When the game's processor and a shader change different bytes of the same 4-byte number at the same moment, may the shader's whole number win (the console documentation does not say which wins; today we keep the processor's byte)?"

## 5. Stages (gates before anything that stores), one commit each

Variable `VICTORY_INPLACE_PRIVATE` = `0` (default) / `count` / `gates` / `mirror`. `gates`: all bookkeeping, every decision NO, nothing stored, no wait taken, "would wait" counted. **`mirror` is refused at start-up until S7.**

| Stage | What | Size (GUESS) |
|---|---|---|
| **S0 (M0)** | port; running | - |
| **S1 (M1)** | `Rmw`, recount with whole / part / bytes per block, single-writer share, straddle test; running, count only | 450 |
| **C1 (card, no game)** | `exact` through the store pass on `Var::Host`: cost at 1 / 8 / 32 / 140 blocks with the log's mix (runs per line included), one pass and split; canaries and controls. **Decides the slice size; dear = `exact` small, then the user** | 350 |
| **S2** | block / ticket states, `consumed`, model test (section 3) | 750 |
| **S3 (M6, gates)** | G1 (5978), G2 (5730, None = wait), strikes, bounces, entry settle, hooks on `consumed`; count run G | 450 |
| **S4 (M3 + M4)** | **one part only**, densest by S1's count; store unit `exact` with marker, mask, arena (tests only; unreachable from any level) | 900 |
| **S5 (M5)** | top-of-`relay_card_back` step, notes, masked H, E1-E15 tests | 600 |
| **S6 (M7, M8)** | canary block, A2, A3, witness, plants, stop lines, injected fault per counter | 550 |
| **S7** | the one line that lets `mirror` through, after independent review of S1-S6's diff, a second refute and MAX's read | 20 |

About 4,000 lines with tests (GUESS; B said 4,500 for W4A-1). **Cut** (B section 5): multi-part scheduling, worker, eviction, A1 per landing, M8 as a stage, S1 + S2 of W4A-1 merged where possible. **Not cut:** entry settle, strike on second writer, masked H on every exit, G1, G2, notes, STALE, canary.

**Proof line (replaces the circular one), two independent sides.** WITNESS, read-only, once a second, at LANDED before H moves: for 1,024 sampled stored dwords, T read by the CPU equals the arena **and** differs from H's old value, while the base's own put counter for that block in that window is 0: nobody on the CPU put it there. Sides: T itself and the base's `piece_at` counter; the arena only says which dwords. Must fail: `storing = 0` gives 0; a wrong slot offset gives below 100 %. Beside it: bytes put by the CPU into IN blocks (must be 0) and, in the eager phases of the same launch, their put bytes at matched draws.

**Run G (nothing stored):** opening scene and a drive, 32 lists, REPLAN_ASK / TAKE on: eligible blocks, one-writer share, **would-wait G1 / G2 / settle per second and ms**, title pages a second in eligible blocks. Go on: would-wait <= 1 ms a frame over 120 s and at least 1 block eligible.
**Run M:** one exe, live hold switch ABAB (eager = hold) x3 at matched draws, **and a level-0 launch of the same copied save before and after**; 0.4.5-exp base, series s, 32 lists, GAME-LOCK, recorder, at most 10 min, the user's eyes.
**Stop lines:** witness below 100 % once; A2 / A3 / canary ERROR; STALE; wrong marker; a CPU put into an IN block; `skip over a stored byte`; stored but not noted; relay write into an IN block; error 87 of ours; **G1 + G2 waits + entry settles > 5 a second for 3 s after the first 30 s, or > 1 ms a frame**; pass > 1.5 ms; free memory < 1.5 GB. Plant not caught = VOID.

## 6. Cost and the smallest first in-game store

| Item | Estimate |
|---|---|
| Whole dwords, all W4A (2.2 MB) | DERIVED 0.12-0.17 ms card (8 MiB = 0.44-0.66 MEASURED) |
| Partly changed bytes, all W4A (1.17 MB) | **unknown, 1 to 25 ms, C1 decides** |
| Compare, twin refresh, barriers | GUESS 0.1-0.3 ms |
| Arena copy, all W4A | DERIVED 0.15-0.35 ms, on the main queue |
| Waits | entry settle <= 1 per 10 s; G1 / G2 new waits: unknown, counted in run G first |
| CPU | landing THREAD time 0.3-0.8 ms less for the covered blocks (B), not frame time |
| **First slice** | up to 8 blocks (DERIVED 28 KB a block a frame), 0.2 MB, about 67 KB in single bytes = **1.2 ms at the worst measured price**, likely less |

Frame: **0 to +1.5 ms slower, GUESS; no speed claim; even a good C1 makes it no win by itself** (ceiling with 9.4 MB / 145 pieces left out: -1.81 ms [-2.52, -1.11], board 06:40). It buys the first real in-game card store, with checks that can fail, and no late CPU put over those blocks.
**Ladder, smallest first, one exe:** (a) run G; (b) **canary block only, 0 title blocks: the first real in-game store, on our own memory, with every stop line on**; (c) 1 title block; (d) up to 8. `store` level and more blocks come after. If C1 is dear, (c)-(d) stay small and the user chooses on `whole`.

## 7. Kept from W4A-1, unchanged

ONE-LANDER; where G1 / G2 sit; notes from the STORED word at the fence; one-writer, CPU-mark and label strikes; hooks on `consumed`. `gen` / plan numbers stay unused at `mirror`. `Shadow::stored` unchanged.

## 8. Not checked; questions for the next refuters

Not checked: the CPU-run copy's wait line by line (A P1-5); exit path of the process (E14); store.rs `exact` shader cost beyond arithmetic; typed view over a whole 64 MiB part (element limit, the byte tests used R8 over 1,277 MiB in an alone test: a window may be needed); whether G2's None is asked under a lock the relay wants; the cost of the canary threads; the recount of W4A (not in).
(1) Can a MAY ticket stay unresolved because the sender waits (10355) for landings that wait for the sender? (2) Is the mask enough for H where two records (layers) store one dword? (3) Is E9 reachable by a good plan? (4) Can a strike from the relay net race the next take? (5) Does the witness's read of T name pages or disturb the copy-back guards? (6) Is the "one writer" test still right when a copy is re-made (new holder) between take and record?

## 9. Sources

- Code graph (`graphify explain`, src-current): relay_card_back, land_card, merge_under_writes, relay_land found; `host.rs::copy_back_done` not matched (method of Shadow). Re-read with git show at 2f35691b6: host.rs 6630-6790, 8818-9110, 9200-9425, 9446-9960, 9997-10070, 10335-10420, 10640-10760; shadow.rs 5705-5770, 5978-6050, 7330-7400; fence.rs 95-150; land.rs 463-520, 675-830. w: store.rs head, store/tests.rs index, inplace_land.rs 1310-1350, 1925-1960, place.rs 395-450; b: bytes.rs, condrace.rs heads.
- Kit graph: one query (CPU and GPU writing the same memory, fences): only page titles, nothing on the case; SILENT taken from docs/contracts.
- Notes graph: two queries (late landing / whole dword / canary; abandoned plan / CPU side left behind): nothing beyond the board rows cited.
- Exa: one search, words only (PCIe byte enables, partial write to host memory): byte enables confirmed; merge in the host's hierarchy from a secondary page; the CPU-against-device race is not covered (GUESS).
- Log 050535 lines 29223-29236; PRIVATE-CARD rows 3, 5; WIRING (told-paths, R2, R3 death, R4-R6 checks, run 1b); LD / CP / GX / MEM / WT.
