# ZEROCOPY-W4A-1: the smallest zero-copy slice that really stores in the game (Opus, 2026-12-01)

Paper and code reading only: no build, cargo, game, card test, git change or post. **NOT REFUTED YET.** Kit 10.0.26100.9661, own words, rule ids of `docs/contracts/`.
Labels: KIT / MEASURED (our run, log, card test) / DERIVED (arithmetic on MEASURED) / CODE (read) / EXA / DESIGN / GUESS.
Lines: plain = base `2f35691b6`, `crates/victory-gpu/src/`. `w:` = `max/w4a` 5946d6621 (= wire e9a651480 + W4a). Runs: 1 = 20261201-035507, 1b = 20261201-050535.
T = title memory. C = a copy's card side. H = its CPU side (`Shadow.data`). twin = the pass's reference on the card. X = a 64 KiB block of slot 1. "In place" = the card stores X's changed dwords into T inside the plan.

## 0. Verdict: BUILD THE SMALLER SLICE (level `mirror`), then `store`

1. **BUILD (M0-M8): the card lands in T, the CPU writes no byte of T for those blocks, H is still kept exact.** H is filled from the **twin**, never from C. The fetch MB stay; the CPU writes into T ("put") are gone. It needs no pull, no plan-number test, no hand-back, no conditional load, no page protection, no title wait, no judge. Most open P0s do not exist in it (section 2).
2. **DO NOT BUILD FIRST: the form without the fetch (H left behind), as R2 / R6 have it.** Killing sequence **S1**, for any leave that misses its settle-and-hand-back (R2's lost lists, room refused at record, synchronous plans): plan j (in place) changes byte b of X; j is told; plan k (first eager plan after the lease, does not touch b) is taken; the title stores b' at b (legal: j's and earlier readers were told). k lands eagerly: C[b] is j's value, H[b] the value from before the lease, they differ, the CPU puts j's value over b'. **Title store lost (LD-A1, LD-A16 duties), no counter sees it.** Cure: at the first eager landing H := twin before the compare. That is M9 (level `store`, same exe): to the game only after run 1's numbers and its own refute.
3. **The volume is real; the old eligibility rule made it nil.** MEASURED (1b, in the scene): W4A = **3.96 MB a frame of 12.98 put (30.5 %)**. The 17.2 % is run 1's average (22-24 % in its scene, 3.0-3.3 MB). Under the designed rule (a straddle mark keeps the block out) W4A would store **0.01 MB a frame (88 blocks)**; **3.93 MB a frame in 140 W4A blocks carry ONLY the straddle mark** (1.115 ms of landing thread time). So the slice exists only if that mark stops barring W4A. It may (2.12).
4. **Speed: none claimed** (section 4). The gain is correctness: no CPU thread writes these blocks late.

## 1. Contract map (kit question first)

KIT: one copy of memory, a GPU store changes T in place and nothing else (LD-A1); after a release with write-back, a value told means the bytes are there (LD-A2); before the tell nothing is owed (LD-A3); a list must see what was written before its submit (CP-A25); the raw shader store names whole 32-bit words, its address alignment is not stated (LD-A13; the by-address load / store section re-read in the kit graph: a 32-bit word, a signed byte offset, nothing on alignment).

| Rule | What the slice does | Standing | Test (case that must fail) |
|---|---|---|---|
| LD-A1 | T gets only dwords the plan's shaders changed (C against twin); the CPU writes no byte of X while an in-place plan of X is in the air | kept on paper | `card_and_cpu_landings_of_a_block_never_overlap` (entry rule off: an older CPU piece ends over a newer store) |
| LD-A2 | stores are in the plan's check list, ahead of our fence; the relay tells after the fence, in order, as today | kept | `the_title_reads_the_stores_once_the_fence_is_told` (pass recorded behind the fence) |
| LD-A3 | T may show bytes before the tell, earlier than today | kept (the console does) | `contract_ld_03` |
| LD-A5, A20, GX-A21 / A22 / A25 / A31 | early tells: bytes are in T at card time, never later than eager | SILENT, not worse | `contract_ld_20`, counted |
| LD-A7 / GX-A12 | null-event give-up stays; in-place bytes do not depend on the relay | broken today, narrower here | `contract_ld_07` |
| LD-A8 | uncached memory is never a candidate | kept | `uncached_is_never_in_scope` (class row removed) |
| **LD-A13** | whole-dword store of a partly changed dword only where EVERY declared writer of X, ever, is W4A (aligned by code and view) and none is an atomic | kept for by-address words; **for descriptor (view) stores the kit text I found is SILENT, EXA carries it** (AMD RDNA2 ISA via board 03:41: a dword store is a dword; D3D12 heap spec: a UAV write changes only its element's bytes). P1 for the refuters | `contract_ld_13`: an aligned and a register-offset program change 1 byte each; only the first is stored whole (W4G treated as W4A must fail) |
| LD-A14 | narrow / unknown: today's path | SILENT, not leaned on | `a_narrow_writer_takes_the_block_out` (class allowed to improve) |
| LD-A15 | a title byte in a dword the GPU writes in flight: either value | SILENT; our stricter "title wins" is given up for that case, W4A dwords only | planted write, counted as raced |
| LD-A16 / **CP-A25** | no T byte goes into H or C on a compare with a lagging reference (gates G1, G2) | kept on paper | `our_own_store_is_not_taken_for_a_title_write` (G1 off: an older value goes up over a newer card store) |
| LD-A17 / GX-A4, A5, A6 | one host queue; the pass begins and ends with UAV barriers | SILENT order, ours stricter | `two_plans_store_in_plan_order` (barrier left out) |
| LD-A18 | a free / decommit / protect waits until no slot of ours is named by a plan in the air | kept (w: own_hook) | `a_decommit_elsewhere_keeps_every_queued_store` (slots released early) |
| LD-A23 | placed textures over X are told by the note (`remapped`) | kept | `a_host_texture_over_an_in_place_block_is_refreshed` (note left out) |
| LD-A27, WT-A20 / A21 | kernel reads see T; kernel writes are the title's, named by the watch, gate G1 | kept / as today | `a_file_read_into_an_in_place_block` (G1 off) |
| MEM-A1, A5, A9, A10 | W4a's hooks; nothing is forwarded with a part over it | kept; **unproven: calls that pass xmem (import parse owed)** | W4a's per-entry tests (hook out: 87 reaches the title) |
| MEM-A11, A33 | no protection, mapping or query answer changes | kept | `the_query_is_equal_with_a_part_open` |
| MEM-A14, A16, A22 | private memory: one address; a remap over it bars | not touched | W4a remap row |
| MEM-A26 / LD-A11 | T always holds the bytes (unlike WC_NO_BACK) | kept | `contract_ld_11` |
| MEM-A29, A30 | never in scope | kept | class table |
| CP-A1 / GX-A17 | a held list is submitted, so taken and refreshed, when its wait is met (CP.md, `submit_split`): title bytes written under the hold are in that take; if X has in-place plans in the air, G1 settles first | kept | `a_title_write_while_the_list_is_held_is_read_and_survives` (take moved before the release) |
| CP-A14 | fewer CPU writes of ours into T | kept, nearer | - |
| CP-A20 | CPU-run copies wait for flights that write what they touch, as today; placed copies 2.15 | kept | `a_placed_copy_into_an_in_place_block` |
| GX-A10, A16 | no card-side wait added | kept | wait counter 0 |
| **WT-A1** | no protection, no fault, no wait of a title store. As today the title's own free / protect call may wait (hook) | **untouched** | `a_title_store_into_an_in_place_block_never_waits` (card stopped) |
| WT-A3, A26 | no handler of ours is used | not touched | - |

SILENT rules used in a title-visible way: LD-A15 (W4A dwords) only. No G-A (no W4G). Not a contract matter but the user should know: an open part keeps its memory locked (cap 256 MiB, M3).

## 2. Every open P0 / P1, for THIS slice

Invariant **ONE-LANDER**: per X, T is written either by in-place plans or by the CPU, never both at one time. X enters only when every CPU landing of X is consumed; it leaves for good ("struck", no re-entry in the run). An eager plan lands after its own fence, so after every earlier in-place plan of X: all plan lists go to one queue and the relay lands in order (CODE, CHECK OF REVISION 2, "one queue").

| # | Finding | Answer, and the test that fails without it |
|---|---|---|
| 2.1 | N1 blind CPU judge | Does not apply: no judge. W4A names the dword by contract; no count licenses anything. (Title bytes beside W4A dwords: 0 of 4.1 G partly changed, MEASURED 1b, information only) |
| 2.2 | N2 failed follow | The decision falls at record, where the follow's result is known. Follow failed, no list, no room, candidate refused = X struck **before the plan's title lists are submitted**, plan lands eagerly, H is exact. `a_failed_follow_lands_by_the_cpu` (stores left on: a sent title byte is in C and not in the twin, so the pass stores it over a newer title byte) |
| 2.3 | N3 two holders, second holder after the flip | Eligible only if exactly one copy was ever a declared writer there: carded, PC memory, window, texture read-back (`declared_writes` 8241 and the texture ranges, not only candidates). A second one strikes X in `submit` (11336) before the plan is published. MEASURED 1b: second copy in 13 of 88 (A) and 35 of 761 (B) blocks. `a_second_writer_strikes_before_its_plan_is_recorded` (candidates only: a PC-memory copy's landing overlaps a store) |
| 2.4 | N4 synchronous plans | `flown == false` at `card_record`: strike, eager; the call has settled (11044). `a_synchronous_plan_lands_by_the_cpu` |
| 2.5 | N5 begin before lookup | Slot lookup and ticket in one OWN section (w: own_hook.rs:415 `begin_take`). Both N5 tests kept |
| 2.6 | N6 stalls | A cost, counted. G1 and G2 use waits that exist |
| 2.7 | N7 where a wait is | Nothing waits in the take. G1 / G2 only return the answers that make today's code wait at its place with its locks (`settle_stale` 10653, `from_writers_checked` 10848). `a_gate_wait_holds_no_lock_the_relay_wants` |
| 2.8 | newer16 window, pull, F ring | Do not apply: no pull. Plan numbers go to a pool nobody reads |
| 2.9 | RMW / atomics | New `Class::Rmw` for every `buffer_atomic_*` (w: writer.rs `view_unit` gives `Unit::Whole` today). Never leased. A plain load-then-store shader races as on the console (LD-A15); ordered title bytes are in the take. `an_atomic_program_is_never_w4a` (today's classifier fails it) |
| 2.10 | untold readers (P0-1) | **Note at the fence from the pass's own STORED word**, at the top of `relay_card_back` (9446, behind `fenced()`): `watch::landed_beside` (3384), and the holder's stamp by a new `Shadow::stored` = `landed_ahead` (7504) without its lazy test, one copy alone. Not from H's diff: an earlier landing may have moved H already, the later plan finds no diff, no note, and a reader that took T in between stays stale. `a_reader_between_two_landings_is_told_twice` (note from the diff); `the_note_is_before_the_ranges_are_let_go` (9887) |
| 2.11 | our own store taken for a title write | **Main P0.** CODE: under flights a copy reads T against H only in `merge_under_writes` (5978) and `same_as_reference` (5730); outside declared ranges nothing is in the air. Sequence S2: plan m-1 stored d (T new, H old); the title wrote another dword of X; the take of m+1 compares, calls d the title's, sends T's d into C after m's shaders wrote a newer d: card data lost. **G1**, behind 6022: a stale block of the span that is in place with a plan in the air is struck and the call returns true (the caller waits for those flights; then H is exact). **G2**: `same_as_reference` answers None (= Unknown = wait). `our_own_store_is_not_taken_for_a_title_write`, `a_reader_under_an_in_place_flight_waits`: both fail with the gate out |
| 2.12 | straddle mark (R6: leaves 0.04 MB) | A value pattern (w: own_count.rs:663), not an address. Where every writer is aligned by code and view no store can straddle; such a pair is two aligned stores. MEASURED: 1.0e-4 of W4A's partly changed dwords (155,205 in about 1.5 G), 2.9e-2 for unknown (run 1). Proof-carried, so **the classifier is reviewed first (M1)**; the mark stays counted. `a_straddling_store_is_never_w4a`: a register-offset program at offset 3 is W4G / W4U; forced to W4A the conformance test loses a byte. **If the review finds one W4A store not aligned by code + view, the slice is dead** |
| 2.13 | held lists GX-A17 | Section 1; no early snapshot exists here |
| 2.14 | told paths (9 rows) | 1, 2 (give-up, origin): bytes are in T already. 3, 4: 2.16. **5 (label / read-back / query of flight n into X that n+1 stores): n+1's pass may run before the relay writes n's label, the label then ends over a newer store.** Targets are known when n is submitted (w: queue.rs:952, host.rs:8385, texture ranges): strike there, before n+1 is recorded, so n+1 is eager. Net: the relay asks before each write; a hit = stop line. `a_label_written_after_a_later_plan_was_taken` (mark set at the write: fails). 6 (data then flag): inside a flight the console orders it no better without the release. 7, 9: as today. 8: no hand-back |
| 2.15 | our CPU writes (placed, title copies: 15 + 3 a frame, 0.024 MB) | Any CPU mark keeps X out; the first on an in-place X strikes it. An older pass may still store over an early placed write; the copy runs again on the card in its own (later, eager) plan and lands after. `a_placed_copy_into_an_in_place_block` ends on the copy's bytes (strike left out: on the pass's) |
| 2.16 | remap / unmap / DirectStorage / kernel writes | Private: no remap (MEM-A14 row bars); backing calls = W4a. Kernel and DirectStorage writes land in T as the title's and are named; G1 does the rest. Overlapped reads the watch never names (R4 K1, MEASURED): today's refresh misses them too; the pass adds only dwords the GPU stored itself. Counted: file reads into in-place blocks |
| 2.17 | per-byte hand-back | Does not apply: none at `mirror` |
| 2.18 | CPU side left behind; buffer texts read H | Not at `mirror`: H := twin at each in-place landing, under `merging`, less `dirty` / `sent.near` (land_card 7336, unchanged). Readers of H on this base: shadow.rs 5755 (G2), merge page (G1), 6544 and 7136 (diagnostics), 6701 / 6776 (takes, not under flights), 7155 / 7223 / 7389 (landings), send.rs 388, 419 (runs just taken). M8 counts each on in-place blocks: that opens or closes M9 |
| 2.19 | older eager landing over a newer store | Entry: `cpu_until(X) <= consumed`, ticket given under CARD_WORK in `card_record`. Hot blocks always have a landing pending, so **one entry settle** in `submit` (as WHY_SYNC's; at most one per 10 s, 20 a run, only if >= 1 MB a frame waits). Leave: ONE-LANDER. `an_older_cpu_landing_never_lands_over_a_newer_store` (rule out); `an_entry_settle_lets_hot_blocks_enter` |
| 2.20 | **new: the live fetch** | Today the relay fetches C live, so H can run ahead of the plan being landed. At a leave: landing in-place k-1 fetched eager k's value into H with the put skipped; k lands, now == H, nobody puts: **T never gets k's store.** Answer: an in-place landing fetches **from the twin**, which holds only values whose pass has run, so T has them, and k's diff against H is k's. `had` (9540, 9815) and `torn` leave in-place pieces alone. `a_leave_after_a_live_fetch_loses_nothing` (fetch from C: T misses k's dword) |
| 2.21 | phantom store: C differs from the twin with no shader store | (a) sends: follow in the same plan; (b) card-to-card refreshes (`record_from_writers` 10884, after the follow): their source is a declared writer of X, so X has two writers; also the target blocks are struck before the list is sent; (c) entry plan: piece refilled C to twin in the prelude; (d) WC_NO_BACK / unified copies out of scope. `a_refresh_from_another_copy_is_not_stored` |
| 2.22 | stale slot, dropped store (P0-2) | A slot of a live allocation is released only with consumed >= A. STALE > 0 = ERROR, stop line, strike, pieces fetched from C and put (the twin did not move, so H lacks exactly them) |
| 2.23 | compare flags against the twin | STORED less than H's diff in a judged piece = ERROR. Listed mismatch 0, flagged-but-equal 0 of 1,947 checked so far (1b) |
| 2.24 | blind cached loads | Whole W4A stores load no T. The audit reads T with the CPU |
| 2.25 | memory | At most 4 parts (256 MiB locked), opened only with > 2 GB free, densest W4A parts first, one open in 5 s. MEASURED residency: part 6 79 %, 16 87 %, 5 59 % |
| 2.26 | an open names every page of its part | X enters only after two askings since the open; the refresh tax is printed |

Tried and did not kill it: a title store between take and pass in a dword the GPU did not store (C == twin, not stored); a same-value title store (named); a title store after tell(n) with n+1 in flight (n+1 stores only its own changes; same dword = LD-A15); a tiny copy sharing X with others (second writer, out); a copy made again (new holder, struck); CPU blend against a later card store at a leave (ONE-LANDER: no put while an in-place plan is in the air).

## 3. Stages, one commit each

Switch: launch variable `VICTORY_INPLACE_PRIVATE` (default `0`), values `0 / count / mirror / store`. `mirror` makes twins for its own candidates only; needs `VICTORY_RELAY=2`, WC_NO_BACK unset, `UNIFIED_BACK=0`, not Wine; else one line and level 0. **Off = byte-identical:** `at_0_no_twin_no_hook_no_pass_no_thread` (call counters 0, export list as today).

| Stage | What | Where | Size (GUESS, code + tests) | Tests first |
|---|---|---|---|---|
| **M0** port | branch `max/w4a-slice` from 2f35691b6, merge `max/w4a` 5946d6621. CODE: `git merge-tree` conflicts in **two files only**: perf.rs (switch list, one hunk), host/modmenu.rs. **Reused as they are:** own.rs, slots.rs, store.rs unit, writer.rs, own_count.rs, rig.rs, follow / compaction / `land_twin`, card tests. **Rework:** W4a (lease stub, review), own_count (marks), store.rs (whole bit). **Not used:** lease.rs (hand-back model, stays test-only), parts.rs | merge | 2 hunks | `at_0_...`; the three inplace_land tests that fail on max/w4a shown old or fixed |
| **M1** class | `Class::Rmw`; straddle out of KEPT_OUT for W4A; one writer ever (all copy kinds); **independent review of writer.rs** | w: writer.rs `view_unit`, `on`; own_count.rs; host.rs 8241, 11336 | 200 + 250 | 2.3, 2.9, 2.12, `contract_ld_13` |
| **M2** state | own_state.rs: per X one atomic {state, ticket, why}, consumed, entry, strike, at most 64 entries a second; random-schedule model test of ONE-LANDER | new | 350 + 400 | ONE-LANDER test, 2.19 |
| **M3** parts | `Key::Private`, `Map::private` (w: slots.rs:56, 232), worker, cap, floor, read check; W4a's close on `consumed` (`NoLease`, own_hook.rs:309); **review of W4a** | new own_parts.rs; inplace.rs 120, 717 | 400 + 400 | P1-4 / P1-5 tests; card test (ignored): stores through an open are named |
| **M4** pass | store.rs `partial = 2` = whole (no load, `v = c`, close follows); a LandPlan of in-place candidates only; decision in `card_record` 8868; `record_store` behind the compare (9227, 9323) | store.rs, inplace_land.rs `plan`, host.rs | 300 + 350 | 2.2, 2.4, 2.21; `a_partly_changed_dword_is_stored_whole_without_a_load`; race with 8 CPU writers of neighbour dwords 0 lost, plain CPU-side control that must lose (condrace harness on `host` memory; never dense masked CAS on the card: it hung) |
| **M5** relay | notes at fence; in-place pieces from the twin; `land::piece_at` 704 branch "no put" (H := now, no watch opening); a batch with an eager plan of X = eager; consumed at 9887 | host.rs 9446-9830, land.rs, shadow.rs 7336, 7504 | 250 + 350 | 2.10, 2.20, `a_landing_of_both_kinds_is_the_eager_one` |
| **M6** gates | G1, G2, strikes of 2.3, 2.4, 2.14, 2.15, 2.21, entry settle | shadow.rs 5978, 5730; submit; queue.rs, texback.rs | 150 + 300 | 2.11, 2.13-2.15 |
| **M7** audit, lines | below | own_count.rs, own_state.rs | 300 + 200 | `the_planted_error_is_caught` (audit off: T stays wrong) |
| **M8** faults | every stop counter fires once from an injected fault; H readers counted | tests | 50 + 300 | `every_stop_counter_fires` |
| (M9 `store`) | no twin fetch; first eager landing: H := twin, then compare (S1); a strike by a title write: after G1's wait T is truth, the take sends what differs | land path | 150 + 250 | `the_first_eager_landing_after_a_lease_keeps_a_title_byte`; own refute |

Order: M0; M1 and M2 beside each other; M3; M4-M6; M7; M8; independent review of the built diff; MAX reads it (CONDUCTOR 6, 7); run.

**First run that stores (`mirror`):** 0.4.5-exp base, series s, 32 lists, copy-all, opening scene, copied save, recorder, GAME-LOCK, at most 10 min, the user's eyes. Ends when 120 s in the scene have passed with the lines below, then a short drive; or at a stop line. Printed once a second:
- `stored in place <MB> a frame in <n> dwords (whole / part), <blocks> of <eligible> blocks`: STORED read back from the card, not our plan. **This is the proof that bytes were stored.**
- `cpu put <MB> a frame, of it W4A <MB>`: **stored + W4A still put = the W4A MB of the writer-class count of the same second within 2 %, else VOID**; `copying back <MB> <ms>` beside it must fall by the stored MB. Fetch MB apart: does not fall at `mirror`, and the line says so.
- `entered / struck (title write, second writer, cpu write, follow, sync, call), entry settles <n> <ms>, G1 waits <n> <ms>, G2 waits <n> <ms>`; MB still in place after 10 / 60 / 120 s.
- `pass <ms>, notes <pages>, parts <n>/4 <MB>, opens <ms>`; `audit A1 <judged> wrong 0 not judged <n>; A2 looks <n> <MB> wrong 0; planted <n> caught <n>`.

**Audit against eager.** A2, every 5 s: at a settle C of every in-place block is fetched and compared byte by byte with T on pages the watch does not name. With all landed, what eager would have put is exactly C there; it uses neither the twin nor H, so it is not blind to the pass's own reference. Any difference = ERROR, STOP-RUN, strike, eager put. A1 at each landing: changed dwords, T against fetched, judged only with no later plan of X in the air. **Planted error** (diagnostics, `VICTORY_INPLACE_PLANT=1`): every 20 s the pass leaves out one dword of one candidate; another time one note is left out. A2 and "stored but not noted" must count them, else the run is VOID.

Stop lines: audit wrong, STALE, stored but not noted, relay write into an in-place block, error 87 (ours), STORED < diff, pass > 1.5 ms, G1 + entry settles > 5 a second after the first 30 s, free memory < 1.5 GB.
Go on to M9 and the A/B: >= 1 MB a frame still in place after 120 s, audits 0, picture clean. Below 0.5 MB: the next slice is the same with several writers of one block told apart by dword range (the second-writer blocks), not W4G.

## 4. Expected effect, honestly

- On record: dropping 9.2 MB / 142 pieces moved the frame by -0.35 ms [-1.10, +0.40] (MEASURED, board 07:21). This slice removes at most 3.9 MB a frame of CPU writes into T, about 1.1 ms of landing THREAD time (1b, count build), on a thread that waits about 13 ms a frame for the card (run 1). It adds the pass (GUESS 0.2-0.7 ms of card time; 8 MiB of whole dwords 0.44-0.66 ms MEASURED), follows, notes, settles. **Frame: 0 +- 0.5 ms, GUESS, inside the noise.** `mirror` fetches as today; only `store` (M9) saves bus bytes, up to about 4 MB a frame.
- Correctness: over those blocks a late CPU landing cannot exist, T is never older than at the fence, null-event give-up and frame origin stop mattering for them. How much of the NPC stretch is W4A data of slot 1: NOT KNOWN (judged stretch carriers include the 32-bit heap, outside slot 1).
- It is the first real in-place store with an audit; what it shows decides M9 and whether G-A is worth asking.

## 5. Not checked

W2 / W3 / W4a line by line (parts only); the overlap form's record order (9323); that tickets under CARD_WORK are in queue order for the synchronous path (M2 test); the copy queue reading the twin while a pass writes it (today's live fetch does the same with C); the 3.93 MB's share with one writer (the 13 / 35 counts are for other rules: run 1 prints it); 256 lists, drive, menu, video; other cards. The console's alignment mode: unknown, not needed for W4A.

Questions for the refuters: (1) are 5978 and 5730 really all reads of T against H under flights, and does every caller of them wait without a lock the relay wants; (2) who can raise `cpu_until` between the entry settle and the record; (3) is the class per declare or per program when one program is bound to a narrower view; (4) `landed_beside` on private memory beside a running asking of the same page; (5) the torn twin read; (6) descriptor stores and LD-A13; (7) does A2 share any input with the pass.

## 6. Sources

- Code graph (`graphify explain` on src-current, graphify-code): callers of `merge_under_writes`, `same_as_reference` (only `title_wrote_in`), `settle_stale`, `landed_beside`, `relay_card_back`, `card_take`, `safecopy::merge`: carried the claim of 2.11. Lines re-read with git show at 2f35691b6.
- Notes graph (graphify query on docs/graph/notes; its MCP tools are not loaded in this session): KIT-MINE-2 V1, the straddle-heuristic board line, WIRING section 4; nothing new.
- Kit graph: two queries and the by-address load / store section; nothing found for descriptor stores. Rule texts from docs/contracts.
- Exa: one search (words only): D3D12 resource-heaps spec (UAV writes modify only their element's bytes; reading while the CPU writes is allowed, torn at worst); opening an existing heap from an address.
- Logs 035507, 050535; `git merge-tree`; WIRING, R4-CONTRACT, R4S-3 + REFUTE, HACKS-1, CARD, board 1811-2064.
