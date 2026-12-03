# TEST PLAN: LD-A1..A24 and GX-A1..A20 (what the zero-copy work owes the contracts)

2026-12-01. Paper only: nothing was built, run or edited. Kit 10.0.26100.9661, own words. Code lines: `build-zerocopy-private-wire` e9a651480, relative to `crates/victory-gpu/src/` (`il/` = `host/inplace_land/`). Card rig files: `build-byte-store` 5d6289402, same folder; its `rig.rs` is identical.

**How to read it**

- "Pinned" = an existing test that would fail if the product code broke the rule. A model or a stand-in is called that and is not a pin.
- "PASS / FAIL (read)" = my reading of the code. No test was run.
- **CPU**: no device.
- **STAGE**: the real host, pattern of `host/card_steps.rs:2764`. Needs `VICTORY_RELAY=2 VICTORY_CARD_STEPS=2`. Its device is the PC's card, or WARP with the diagnostics feature and `VICTORY_D3D12_WARP=1`.
- **WARP**: `il/rig.rs Rig::new` + `il/store/tests.rs:274 warp()`.
- **CARD**: `Rig::on_card` + `il/private.rs Alloc(Var::Host)` + `il/mix.rs Title::private`.
- **GAME**: a count in a run.
- WARP stores are CPU stores: it proves bytes and order, never a bus race (A14, A15, a stale load).

All 77 test names cited in section 5 of the two contracts exist at e9a651480 (lines moved by up to 90). **No test is named `contract_*` in any worktree: none of the missing tests is written.** Of the existing ones, few run product code end to end: `land/tests.rs:259`, `shadow.rs:8142, 8208`, `host/card_steps.rs:2764`. The rest are parts and models.

---

## 1. The ten tests that matter most

| # | For | Test | Where | Today | Needs a card |
|---|---|---|---|---|---|
| 1 | (a) | `contract_ld_15_whole_store_race_on_var_host` | CARD: `condrace.rs race()` with a new kind | never run on the title's memory kind | **yes** |
| 2 | (a) | `contract_ld_01c_a_title_byte_taken_in_is_not_stored_back` (phantom store) | WARP: `store/tests.rs land_on_warp`, two landings | R5 not built | no |
| 3 | (a) | `contract_ld_01_a_whole_store_touches_no_neighbour` | WARP + the mask model `expected_row`; again on CARD | R5 not built | WARP for the logic, card for the claim |
| 4 | (c) | `contract_gx_17_a_write_while_held_is_read_and_survives` + `contract_gx_01c_...` (queue wait) | STAGE, with one added hold fence | eager PASS (read); leased: not built | no (card for the leased half) |
| 5 | (b) give-up wait | `contract_gx_12_a_null_event_wait_returns_only_at_its_value` | CPU: `fence.rs with_fence` + the title's slot 0x48 | **FAIL**, and two existing tests pin the failure | no |
| 6 | (b) data then flag | `contract_ld_02_told_only_after_stores_and_landings` (fence, label, flag) | STAGE, then CARD with a leased part | eager PASS (read), not pinned | card for the store half |
| 7 | (b) throttle 0 | `contract_gx_21_default_origin_waits_for_the_frame` + `contract_gx_26_flip_...` | CPU: `throttle.rs` timeline at the DEFAULT level | **FAIL** (the opposite is pinned: `throttle.rs:898`) | no |
| 8 | (b) kernel | `contract_ld_27_wt_20_kernel_both_directions` | CPU in `victory-hle` + STAGE | **FAIL** for overlapped reads, and for lazy-ahead pages written out | no |
| 9 | (b) frees | `contract_gx_10_free_remap_over_a_lease_and_over_a_flight` | CPU model on `lease/tests.rs`, then CARD (`private.rs:1158`) | eager: not pinned; lease: not built (W4a / W5a) | card for error 87 |
| 10 | (b) hand-back | `contract_ld_01b_hand_back_puts_only_changed_bytes` | CPU (`shadow.rs land_tests`, `safecopy.rs`) | **FAIL at byte grain**, PASS at dword grain; texture read-back FAIL at span grain | no |

**WaitX** (`contract_gx_18`) is eleventh: FAIL today, but 31 run logs since 28 Nov (several builds, upstream's included) hold no "method not implemented" line for any object, and every unwritten slot logs once (`object.rs:290`). The game did not call it in those scenes.

**Rigs.** Tests 2 and 3: `land_on_warp(pieces, perturb, stale, ..)` already plants title bytes and stale slots; they need a two-landing variant and a "store only where all four bytes changed" mode. Test 4 needs an addition to `rig.rs`: a hold fence (`queue.Wait(hold, n)` before `ExecuteCommandLists`, signalled by the CPU), because `Rig::run*` submits and waits in one call and cannot keep a list in the air. Test 1 needs `Var::Host` in the lists at `condrace.rs:496, 549` and one new kind. Test 9 re-uses `card_private_calls_inside_an_open_part`.

### The ten, as designs

**1. Race on the real memory kind (CARD).** Fact first: `xmem.rs:98-101, 153` keeps `protect & 0x1ff`, so the title's write-combined private heap is host `PAGE_READWRITE` + write watch = `Var::Host`. `card_condrace_race` and `_stale` ran HostWc and PlainWc only; `card_bytes_race` ran PlainWc and Plain; `card_private_parts_race_g2` (`mix.rs:1672`) is the one race on Host, and it is not the conditional or R5 store. Setup: `Alloc::new(HEAP, Var::Host)`, one part opened, N target dwords, 3 CPU threads storing (i) other bytes of the same dwords, (ii) neighbour dwords of the same line, (iii) the same byte. Act: store whole only where all four bytes differ from the twin, no load. Assert: 0 CPU bytes undone in (ii), and in (i) for every dword the rule does not store; in (iii) each byte is the CPU's value or the card's, never a third; 0 card bytes missing. Must fail in the same run on Var::Host: 1a (whole store, stale other bytes), 1b (plain load + store), 1c (masked CAS); if one does not lose, the overlap is too small and the row proves nothing. Must pass: typed R8. Report losses per million in-flight stores. LD-A15 is SILENT, so (iii) is a legality check; (i) and (ii) are LD-A1 duties.

**2. Phantom store (WARP).** Setup: title = twin = card side; the title stores 4 bytes of dword d (value 2); they are merged into the copy and sent up (`merge_under_writes`, `shadow.rs:5954`), and the same step brings the twin up. The title stores d again (value 3). Act: a landing in which no shader writes d. Assert: title d = 3, d not listed, `gens` unchanged. Must fail: skip the twin update of the merge step; then all four bytes of d differ from the twin and value 2 is stored over value 3. This is R5's first question ("differs from the twin" is not "the card's program wrote it") and the cheapest way to kill or keep it.

**3. No neighbour (WARP, then CARD).** Setup: pieces whose masks run through every byte mask (`PARTIAL_MASKS`, `store/tests.rs:45`), title bytes `perturb`ed in every byte the card did not change. Act: one landing in R5 mode. Assert: title differs from before only in dwords with mask FULL; the twin moved in exactly those; `STORED` = number of FULL dwords. Must fail: (i) a 16-byte store over a lone FULL dword, (ii) today's `partial = 1` mode, (iii) a piece that starts 2 bytes off a dword (the address rounds down; it must be refused, not stored).

**4. A title write while a list is held (STAGE).** Three holds, because CP-A25 allows any of them and the design names one: (h1) a list value wait met by a later CPU store (GX-A17; `queue.rs:213 submit_split`, `:133 submit_cut`), (h2) a queue Wait met by the CPU's own fence Signal (GX-A1; `queue.rs:808`), (h3) an open list not yet closed (GX-A2; FAILS today on its own). Setup: title buffer A, list L dispatches A -> B and then writes A's dwords 4k. Submit L held; the title writes bytes of A that L only reads and bytes L never touches; release. Assert: B holds the new bytes (the shader read them); A's untouched bytes survive; A's shader dwords are the shader's; no ticket for A is taken before the release. Must fail: (i) a refresh or snapshot at the take with no second look at release, (ii) a pass that stores A's whole block from before the release. Run once with a placed copy in L: the map says it reads its source at RECORD time; by `place.rs:237 prepare` its upload bytes are read at submission and only a refresh comes earlier, so this run decides.

**5. Null-event wait (CPU).** Setup: a fence at 0, the title's slot 0x48, a thread that sets 1 after 1.5 s. Act: `SetEventOnCompletion(1, null)` through the slot, with late on and with late off. Assert: S_OK, elapsed >= 1.5 s, completed >= 1 at return. FAILS today: gives up with E_NOTIMPL after one settle plus 250 ms (wide) or 250 ms, a settle and 250 ms (narrow), at once with late off (`fence.rs:95-180`). **Two existing tests assert the violation and change in the fix's commit:** `signals_set_waiting_events` (`fence.rs:272`; its `wait(f, 9, null)` expects E_NOTIMPL) and `a_narrow_fence_wait_settles_once_it_has_stood` (`:367`, "never reached: false"). Lease half: with a block leased by an unfinished plan the call does not return before that plan's fence; must fail: the give-up path with the block still the card's.

**6. Told after (STAGE; CARD for stores).** Setup: 24 blocks written by flight N, a fence signalled behind it, an end-of-pipe label in a write-combined page and one in a GPU-uncached page; a watcher thread polls each and, on seeing the value, reads all 24 blocks. The flight is held by a fence so that "before" is observable. Act: release, 200 rounds, through `Host::relay_land` (`host.rs:9878`) and again through `Host::settle`. Assert: whoever sees the fence, the event, the WaitOnAddress wake or either label sees every byte; nothing is told while held. Must fail: a test hook that runs `Late::Signal` before the merges, and one that runs `Late::Write` first. Store half: the plan's stores are behind the fence that tells; a hook that tells before it must fail. Second case (map item 5): plan N+1 in the air stores the block N's label lies in; the label survives unless N+1's shader wrote that dword. Shader-written flag: count the pieces where the flag's job ends before the data's (`land::each` runs 64 KiB jobs in parallel); no assertion (section 5, item 7).

**7. Origin and flip at the default level (CPU).** Setup: `Book` with frames whose writer flights land late; the level read from its default (0). Act: `frame_wait(true, token)` and `frame_wait(false, ..)` as `frame.rs:335` calls them. Assert: the origin of frame N+P is not handed out before frame N was shown (GX-A21 + A22) and, as our A31 guess, its flights landed; the flip of F is not told before F's present was handed over and its flights landed. FAILS: at level 0 nothing waits (`throttle.rs:606-624`). Must-fail control: level 0; must pass: level `gate`. Present is not asserted: PresentX returns once its resources are queued (`[kit-ref:c9a4726e] :: [section redacted] ; only a present whose token came early waits (GX-A23). Lease rule: no lease may lean on this level, so add a GAME count "title read of a leased block after an origin, with no fence between".

**8. Kernel, both directions (CPU, STAGE).** The kernel **writes** title memory (ReadFile, fread, DirectStorage by address and by page: WT-A20, A22, A23). Setup: a leased block with a plan in the air. Act: ReadFile into 64 bytes of it, synchronous and overlapped. Assert: the block is demoted and its plan waited before the host call; the file's bytes stand at the end, and so do the shader's beside them. Overlapped FAILS today: the guard window closes at the call (`files.rs:689`, its own comment); by page nothing faults at all. The kernel **reads** title memory (WriteFile, send, DirectStorage source: LD-A27). Act: WriteFile from a range with a landing pending, and from a lazy-ahead page. Assert: the file holds the card's bytes. FAILS with lazy on (`lazy.rs:38-43`; WriteFile is not hooked in `victory-hle`); PASS (read) at defaults, where nothing is withheld after the fence. Must fail: the lease check left out of `kernel_writing` (`watch.rs:5635`).

**9. Frees and remaps (CPU, then CARD).** Setup: (i) eager: a flight in the air over a range the title frees and re-allocates at the same address with a pattern; (ii) lease: a block the card owns in plan m. Act: release, decommit and remap through the hooked exports (`xmem.rs:2575`). Assert (i): a title that waited for the fence first finds its new pattern intact for 200 rounds; one that did not gets no crash (GX-A31 SILENT: no promise on bytes). Assert (ii): the call is not forwarded before `consumed >= newest` at the bar and the hand-back ran; error 87 of ours never reaches the title; no take after the bar names a slot. Must fail: forward before the wait. Nothing pins (i): `title_memory_freed` (`watch.rs:6287`) waits for no flight. (ii) is W4a / W5a.

**10. Hand-back grain (CPU).** Setup: `copy_of` with a declared range; the card changed byte 0 and byte 60; a title thread counts up byte 1 (same dword) and byte 32 (between) all the while. Act: `relay_merge`, `card_merge_relay`, `land_card`, `hand_back`, `texback::land`. Assert: 0 increments lost. Reading says: byte 32 is safe in all buffer paths, because the put stores only dwords that differ (`safecopy.rs:289 put_changed`); the map's item 8 ("span-wise") holds only for `VICTORY_EXACT_BACK=0` and for the texture read-back, which reads the whole allocation, tiles for a while and writes it all back (`texback.rs:440-481`, default `(0, size)`). Byte 1 is lost in a window in every path: a 32-byte block is loaded, blended and stored by whole dwords (`safecopy.rs:78-135`). Must fail: EXACT_BACK=0 must lose byte 32. Do not fix byte 1 before the count says dwords race (run 1b: 0 of 4.1 billion in one scene).

---

## 2. LD-A1 to A24

| Rule | Pinned today | Today | Smallest test: setup / act; **must fail** | Tag |
|---|---|---|---|---|
| A1 one copy, in place; unstored bytes stay | `shadow.rs:1673, 8208, 8142`; `safecopy.rs:468, 563`; `land/tests.rs:259` (all writers own whole dwords) | PASS at dword grain; FAIL at byte grain (test 10) and in the texture read-back | `contract_ld_01`: 4 MiB watched private memory, a flight writing every 4th dword through the real `relay_land`, 3 threads on the other dwords, one on other bytes of the same dword; every own value is found before it is replaced. **EXACT_BACK=0 loses dwords** | STAGE; CARD for stores |
| A2 write-back, then the value | `shadow.rs:8099` is a stand-in (no `relay_land`, no `fence::set`); `fence.rs:336` likewise | PASS (read: `host.rs:10000-10070`) | test 6. **tell before merge** | STAGE, CARD |
| A3 nothing owed before; never claim early | none | PASS (read) | `contract_ld_03`: flight held; title bytes unchanged, fence and label unset for 300 ms; release; all there. **a hook that sets the value at submit** | STAGE |
| A4 the title picks the flushes | none (`queue.rs:1498` checks the slots answer) | PASS: both forms go to `signal` (`queue.rs:766, 916`) | `contract_ld_04`: SignalX(0), Signal2X(null), Signal2X(no write-back) behind a held flight all stay unset until it landed. **a path that answers at once** | STAGE |
| A5 SILENT: a plain Signal | none on real code; `queue/behind.rs:1519` is the line model | PASS (read: `late_signal` `host.rs:6454` stays behind while `settling`, which the relay sets) | `contract_ld_05`: as A4 for Signal, plus a Signal made WHILE the relay lands (the line is empty then). **`settling` not looked at: set early** | STAGE |
| A6 REF GX-A4 | - | - | see GX-A4 | - |
| A7 REF GX-A12 | the violation is pinned (`fence.rs:272, 367`) | **FAIL** | test 5 | CPU |
| A8 fence and label memory is prompt | lease side only: `il/own.rs:600`, `il/own_count/tests.rs:262`, `il/tests.rs:898` | PASS (read); label landing has no class check | `contract_ld_08`: a label in a COHERENT + NOCACHE range lands with its flight with lazy, `unified_back=1` and on demand each on. **a switch that keeps it back** | STAGE |
| A9 coherent memory: GPU flush only | none | PASS (read: same path as all) | `contract_ld_09`: test 6 with the range recorded COHERENT; no extra wait. **`unified_back=1` fails the read** | STAGE |
| A10 REF MEM-A27 | none | - | none of its own: A2 over a NONCOHERENT range | - |
| A11 REF MEM-A26 | `shadow.rs:8344, 8439, 8540`; `lazy.rs:1052, 1097`; `shadow.rs:10893` says the class rule is not the contract | PASS at defaults; **FAIL with `unified_back=1` or `wc_no_back`**, by design (0.4.5-dev.1 shipped `unified_back 1` per PROJECT.md; the dev.2 log read shows 0) | `contract_ld_11`: WC range with landing postponed; a title read, a title write beside, a host call reading: all see the card's bytes. **`unified_back=1`** | STAGE |
| A12 REF MEM-A29/A30 | `il/tests.rs:898` (count only) | first half PASS (read); second half **FAIL** (no hook on a later VirtualProtect) | `contract_ld_12`: GPU read-only range never declared or fetched; protect it writable: then it must be. **today's record** | CPU |
| A13 raw store = whole dwords, address not stated | classifier: `il/writer/tests.rs:232, 262, 376, 429`; `il/own_count/tests.rs:584`. Section 5 lists `shadow.rs:3907`, a byte diff that pins nothing about width | classifier PASS; the landing does not know the width | `contract_ld_13`: two programs, aligned and register-offset, change 1 byte of a dword; only the aligned one may be stored whole; an address 1 to 3 off a dword never. **W4G treated as W4A** | CPU + CARD (`bytes.rs:761`: its unaligned rows assert nothing; make them assert) |
| A14 SILENT: narrow writers | hold-back: `il/store/tests.rs:698`. Byte store: `bytes.rs:221, 495` (card, ignored) | eager merge: **FAIL in the race window**; R5 pass: not built | `contract_ld_14`: an R8 writer changes byte 0, a thread counts up byte 1; CPU path = test 10, pass = test 1 on `Var::Host`. **16-bit masked control loses** | CPU, CARD |
| A15 SILENT: both sides, one byte | `shadow.rs:1734, 8208` (dwords); `store/tests.rs:1979`, `mix.rs:1672` (card, ignored) | PASS for "one of two values" (read); same-dword window as A14 | test 1 (iii). **plain-load read-modify-write** | CARD |
| A16 REF CP-A25, CP-A2, GX-A17 | `shadow.rs:1673, 1734, 7944`; `host.rs:7870, 7990`; `tiles.rs:1164` | buffers PASS at dword grain; **texture read-back FAIL** (whole allocation written back) | `contract_ld_16`: a title write after submit, before landing, into (i) another dword, (ii) another mip of the allocation, (iii) a block being handed back; survives. **texback with `same` off loses (ii)** | CPU / STAGE |
| A17 REF GX-A6/A5 | `host.rs:4075`, `host/flight.rs:603, 672, 694` (pure parts); `host/card_steps.rs:2764` | ASSUMES with capture off | `contract_ld_17`: flights N and N+1 over one range, N+1 held; landing N stores no byte only N+1 wrote, capture 0 and 1. **capture 0 with N+1 not held** | STAGE |
| A18 REF GX-A10 | none | not pinned | test 9 (i) | CPU |
| A19 REF GX-A21..A23 | model: `throttle.rs:736, 828, 1070, 1143, 1224` (levels above 0) | **FAIL at the default level** | test 7 | CPU |
| A20 SILENT: frame events and data | none | our guess FAILS at level 0 | `contract_ld_20`: read-backs of frame N are there before the origin (which one: section 5, item 13). **level 0** | CPU model; GAME count of reads with no fence before them |
| A21 query results | none (`list.rs:2912` tests bounds; `queue.rs:1573` our clock) | **FAIL** (`list.rs:1830`: 1<<20, 1, 0, our clock); "two timestamps rise" PASSES | `contract_ld_21`: an empty draw resolves 0 and 0, a full one > 0 and 1. **today's constants** | STAGE, with a draw |
| A22 LIMIT: unresolvable query | none | PASS (read: fixed values, bounds checked) | `contract_ld_22`: resolve never-begun queries; no hang, no write past the range. **bound removed** | CPU |
| A23 swizzle layout | `texback.rs:692, 714, 747, 910, 948, 958, 998` | covered kinds PASS; **second half FAIL**: four (size, format) kinds (`texback.rs:42`) | `contract_ld_23b`: a shader writes a 512 x 512 texture of another format; the title reads it after the fence. **today: the old bytes** | STAGE; GAME for which textures are read |
| A24 REF MEM-A22 | `watch.rs:10155, 10540` (views, not page-mapping copies) | not pinned | `contract_ld_24`: a block named through a page-mapping destination lands through the pool view; the destination's GPU view reads it. **landing through the destination address** | STAGE |

## 3. GX-A1 to A20

| Rule | Pinned today | Today | Smallest test: setup / act; **must fail** | Tag |
|---|---|---|---|---|
| A1 queue Wait holds only its queue | model: `queue/behind.rs:1441`; `fence.rs:272`. The opposite is pinned: `a_present_goes_behind_everything_before_it_met_or_not` (`behind.rs:1491`) expects the held run to go at a present, `FORCED_HERE == 1` | **FAIL when a present comes first** (`forces()` `queue.rs:121`; in the line `behind.rs:409, 422`). Seen in play: 5 of 31 logs say "a queue still stood at a wait at a present", one with 8 non-zero report lines of 1,056 | `contract_gx_01`: Wait(f,5) + a run on queue 2; work and a Present on queue 1; nothing met for 1 s: run 2 has not gone; `set(f,5)`: it goes. **default `VICTORY_WAIT_FORCE`** | CPU model; GAME count by fence |
| A2 execute before Close | none | **FAIL** (`execute` `queue.rs:575` takes the host list; `close` `list.rs:730`) | `contract_gx_02`: execute an open list; later work on that queue stays out until Close; every command of both halves runs once. **today** | STAGE; GAME: count open lists executed |
| A3 LIMIT around A2 | none | no promise | `contract_gx_03`: close from thread B while C uses the queue: no deadlock (30 s watchdog). **a queue lock held across the execute** | CPU |
| A4 no flush at submit | `queue/behind.rs:1392, 1463` (joining, model) | PASS (read) | `contract_gx_04`: three submissions joined; each fence value only after its own work. **values told at the join** | STAGE |
| A5 overlap unless synced | none | PASS (read: barriers kept, `list.rs barrier`) | `contract_gx_05`: write a UAV, the title's barrier, read: the reader sees it; again with a split barrier. **barrier dropped** | WARP (debug layer) |
| A6 SILENT: completion order | model: `behind.rs:1441, 1519`; `host.rs:4075` | PASS (read) | `contract_gx_06`: Signal, SignalX, Signal2X behind 8 flights of two queues are told in order after landing. **second queue's flight skipped** | STAGE |
| A7 LIMIT: no re-execute while running | none | while running: no promise. **The normal second execute after completion, which the page allows once closed, FAILS on the plain path (read):** `detach` (`list.rs:526`) swaps in an empty host list, so a second ExecuteCommandLists without Reset runs nothing; `VICTORY_THIN=1` keeps the recording. Not in README section 5 | `contract_gx_07b`: execute, wait, execute again with no Reset: the buffer's counter is 2. **today 1**. `contract_gx_07`: execute, Reset, re-record; the flight runs the first recording | STAGE; GAME: count second executes |
| A8 Reset while executing | none | PASS (read: `detach` takes host list, uploads, state) | gx_07 with the upload memory filled over after Reset. **uploads freed at Reset** | STAGE |
| A9 allocator after the GPU is done | none | PASS (read: host lists given back after landing) | `contract_gx_09`: 64 lists cycle one allocator with flights held; no host list is reused before its flight ran. **hold released early** | STAGE |
| A10 LIMIT: give up memory after the fence | none | not pinned | test 9 | CPU, CARD |
| A11 LIMIT: queues not thread-safe | none | no promise | `contract_gx_11`: two queues, two threads, 10^4 submissions: no deadlock, each queue in order. **lock held across title calls** | CPU model |
| A12 value reached; null event | `fence.rs:272, 315, 336, 367, 397` (two pin the give-up) | **FAIL** (give-up) | test 5 | CPU |
| A13 REF LD-A4 | `queue.rs:1498` | PASS | LD-A4 (section 5, item 6 on gx_13) | STAGE |
| A14 REF LD-A5 | as LD-A5 | PASS (read) | LD-A5 | - |
| A15 REF LD-A2/A3/A8 | `queue.rs:1573` (the write alone) | PASS (read) | test 6, the label half | STAGE |
| A16 LIMIT: an unmet wait hangs | give-ups pinned: `throttle.rs:875`, `behind.rs:1621` | gx_16 as worded PASSES (read: `WAIT_FORCE=0` holds; the default logs and counts). The duty "never a silent skip" FAILS from the second forced wait on: the WARN is once, only a rate goes on | `contract_gx_16`: 3 unmet waits over 3 presents give 3 counted lines with fence and value. **`ONCE.call_once`** | CPU |
| A17 list value wait | `list.rs:2854` (mask and compare only) | PASS (read); a list is held whole when cuts are off (README row 11) | test 4 h1. **value or bytes read at submit** | STAGE |
| A18 WaitX | none; slot 37 is a logged stub (`queue.rs:1431`) | **FAIL**; 0 calls in 31 logs | `contract_gx_18`: WaitX(f, 5, null), then a run: the run waits. Kit nuance: null leaves the prefetch parser and constant engine out (`waitx.md :: Remarks`), so "exactly as Wait" is our allowed wider stall, not the rule. **today's stub** | CPU |
| A19 REF CP-A2, CP-A25 | stand-ins: `passframe.rs:448, 506`; `card_steps.rs:2764` | ASSUMES | test 4, and: the title rewrites a range after the fence of N while N+1 and N+2 fly: each reads its own. **one host copy (README row 2)** | STAGE |
| A20 SILENT: in-flight limits | none; caps are ours (32 lists, 64 submissions) | no promise | `contract_gx_20`: caps 1, 2, 32, 256: same order of everything told, only time moves. **a cap that reorders** | CPU model |

**Outside the range asked, but a lease needs them:** GX-A21 to A26, GX-A31, LD-A27, WT-A1, WT-A14, WT-A20, WT-A22, MEM-A11 / A33 (a leased page under a query).

---

## 4. Tests that FAIL today (by reading; none run)

- Section 5, as worded: LD-A7, LD-A12 (second half), LD-A19 / A20 (default level), LD-A21 (occlusion half), LD-A23 (second half), LD-A27 (lazy on); GX 01 (a present in between), 02, 18, 22, 23, 24, 26. GX 28: no bundle path, never called in 31 logs. GX 12 and 13 fail too but are not violations (section 5, items 5 and 6).
- Not in section 5, also FAIL: LD-A14 byte grain, LD-A16 texture read-back, GX-A7 second execute, LD-A11 under `unified_back=1`, GX-A16 "never silent".

**The three worst for a user's game** (my ranking):
1. **GX-A21 / A22 / A25 with LD-A19** (gx_22, gx_26, gx_21 at the default). Origin and flip are clock ticks at `frame_throttle=0` (all 1,467 report lines of the dev.2 log read) and the title's period (3) is logged and unused. Candidate cause of the stretch at more lists; the gate that closes it costs 8 to 9 ms (board). No lease or pull may rely on frame reuse until it holds.
2. **LD-A23 with A1: a GPU-written texture outside four kinds is never landed.** The title's CPU reads old bytes for ever, not for a frame. Candidate for the stale baked skins; unproven, a read-watch run by kind decides it.
3. **GX-A1 / A16: a present releases queue waits that were never met.** The one seen firing in play (5 of 31 logs). Work runs before the fence it waited for (depth pyramid, culling input). Rare so far, and a hole for a held lease.

Worst for zero copy rather than for a picture: LD-A7 / GX-A12 (0 of 31 logs show "blocking fence wait timed out": latent).

## 5. Rule ids and claims the design, the map or the contracts get wrong

1. R3-8 and R5 cite **LD-A16** and **LD-A11** as rules: both are REF. Cite CP-A25 + GX-A17 (and GX-A1) and MEM-A26. Same for **LD-A7** (owner GX-A12) and **LD-A19** (GX-A21..A23) in CHECK 3 and the map.
2. "LD-A15 kept" (R4): LD-A15 is SILENT, there is nothing to keep. The binding rows are LD-A1 and the section 3 duties of A15 and A16, which are our guess: a DESIGN row.
3. Map item 2 names **Present**: no axiom makes PresentX wait (GX-A23: an early token only; GX-A25: throttling is at the frame wait). LD-A19's section 3 and 5 wording ("PresentX return") over-reaches. **LD-A20** is SILENT, so "today's violation" is wrong for it: the violation is GX-A21. GX-A26 and GX-A31 are missing.
4. Map item 3 and R4 point 4 ("kernel reads"): ReadFile, fread and DirectStorage **write** title memory (WT-A20, A22, A23). **LD-A27** is the other direction (WriteFile, send) and has no row in the design.
5. `contract_gx_12` (a lower signal leaves the higher value) has no text behind it: the fence Signal page says the CPU sets the value, the completed-value page says current value. V8 / README row 9 is not a violation of GX-A12; keep it as a count of lowering signals.
6. `contract_gx_13` first half asserts a freedom as a duty (telling an unflagged label after landing is stronger, not wrong). The flagged half is LD-A2.
7. Map item 6 (data then flag): an end-of-pipe flag is LD-A2 and is ordered today (read). A **shader-written** flag has no axiom: reading it without a write-back is the title's misuse (LD-A3). The kit's store intrinsics have a cache-control flag at L2 level (`[kit-ref:adc5a007] :: [section redacted] 
8. "MEM-A14 atomic remap" (the row does not say atomic; MEM-A22 is GPU page tables only) and "CP-A2 not used here" (the pull's snapshot is a read moment): CHECK 3 said both, R3-8 still has them. CP-A7 and LD-A5 are still missing there.
9. GX-A17 alone is not "the held list": GX-A1 (queue Wait met by a CPU Signal) and GX-A2 (open list) hold too.
10. LD-A13's whole-dword clause is for the raw store (and the value and query writes); a typed 32-bit store is not in it. W4A / W4G rows must say raw store.
11. Map item 8 "span-wise": true for the texture read-back and `VICTORY_EXACT_BACK=0`; buffers are dword-wise. README row 13 reads as if uploads die at Reset: `detach` moves them to the flight.
12. R3 CHECK 2 P1-2 ("the real heap is Var::HostWc") is wrong by `xmem.rs:153`; R4 CHECK 1 P1-5 corrects it. R4's "write-combined attribute kept as the query shows it" does not exist on the host page.
13. LD-A20: section 3 says the next token, section 5 says origin N+P. Pick one before writing the test.
14. R5 says "LD-A13 not needed": true for the address, but "all four bytes changed, so the GPU wrote all four" is a claim about our twin, not a contract row (test 2).

## 6. Order of work

1. CPU, no card, one commit: tests 5, 7, 10 and GX-A1, A16, A18. Each asserts the contract and is `#[ignore = "<violation id>: fails today"]` until its fix; run by name, so the red list is visible. The three existing tests that pin violations (`fence.rs:272`, `fence.rs:367`, `behind.rs:1491`; `throttle.rs:898` pins the default) change with the fix, not before.
2. WARP: tests 2 and 3 before any R5 code; the must-fail controls are the proof.
3. STAGE: tests 4 and 6, then LD-A16 texture, GX-A7 second execute, LD-A23b.
4. CARD, one held window: test 1 first (it can kill the route), then the card halves of 6 and 9, then A13's unaligned rows with asserts. One card, one driver: say so.
5. GAME counts on the next run, no run of their own: forced waits by fence and value, second executes without Reset, open lists executed, shader-flag pieces, lowering signals, reads of a leased block after an origin with no fence.

## 7. Not checked

No test was run; every PASS and FAIL is from reading. The log counts cover opening-scene and short play runs (31 logs under `rel045-dev2-check`). Whether WARP opens private memory in place was not checked (it opens section parts: `il/parts/tests.rs:65, 153`). Not read: `late_exact`, the recorder, DMA queues, the thin path beyond GX-A7, Wine. Map lines were re-read only where this file cites them. The code graph (`src-ondemand`) gave callers; it answers `queue.rs::wait` as ambiguous and does not link title slots or exports to callers, and kit section headings under `reference/` pages resolve only as whole pages. Exa was not used: no question here needed the web. The design moved to R5 while this was written (05:11); tests 1 to 3 target R5 and serve byte stores too.

---

## Addendum 2026-12-02: the direct send from title memory (VICTORY_LOW_L0_DMA, max/substrate-wire 5fbeaad01)

Two rows, both tied to README section 5 rows 30 and 31. Paper only; nothing below is built.

| # | For | Test | Where | Today | Needs a card |
|---|---|---|---|---|---|
| 11 | (a) LD-A1 statement 3 | `contract_ld_01d_a_live_sent_byte_is_not_stored_back` | CPU/WARP on `Shadow::land_card` and `card_merge_relay` with an L0 ring span (pattern of `ring_attribution_counts_only_the_opened_span`) | **FAIL (read, RING-PUTBACK-1.md)** with `UNIFIED_BACK=0`; not reached with `unified_back=1` (GPU-RO memory left on the card) | no |
| 12 | (b) CP-A2 through GX-A21 | `contract_cp_02b_no_late_read_after_done_was_told` | CARD: `CARD-CANARY-1` flight-snapshot case (record, rewrite, execute) driven by the frame timeline of `throttle.rs` | **FAIL** at throttle level 0 (MEASURED on the card: the flight reads the rewrite); expected PASS when origin N+P waits for frame N's flip (GX-A21) | **yes** |

**11. A live-sent byte is not stored back (CPU/WARP).** Setup: a shadow with an L0 ring span over a GPU-read-only run (MEM-A29); refresh copies title dword d = 1 into the held copy; the title stores d = 2; the direct send copies d = 2 to the card at execution; the title stores d = 3 after execution. Act: the landing of that flight; no shader writes d. Assert: title d = 3, nothing put back in the ring span, the land count for the span is 0. Must fail: today's merge with `UNIFIED_BACK=0` (it reads card 2 vs held 1 as a GPU store and writes 2 over 3). Positive control: a real shader store in a range outside the ring span still lands (so the test is not a blanket skip). Second control: `unified_back=1` reaches the same result by the class rule, so the two paths agree. Owner rule: LD-A1 (bytes the GPU never stores keep the CPU's value); MEM-A29 makes the GPU-RO claim; PB-23 (host rule, stricter) adds nothing here.

**12. No late read after "done" (CARD).** Setup: the card canary's ring slot; a flight records a direct copy of it; the frame timeline hands the title the origin token that, on the console, follows that frame's flip (GX-A21, GX-A22 with the title's period); the title rewrites the slot only after it holds that token (the GX-A31(b) reuse pattern, SILENT: we test the strictest reading). Act: execute the flight. Assert: the destination holds the bytes from before the rewrite. Must fail: throttle level 0 (the token is a clock tick, the rewrite lands before the execution: the canary's 4096-byte mismatch). Must pass: a fence-paced rewrite (GX-A10), which our fences already honour (PB23-TITLE-SYNC-1.md). Cost to measure beside it: origin hold ms per frame at the honest level; the board's figures disagree (8-9 ms in README row 1, ~43 ms frame time with the gate at board 12:00 11-30), so the number is owed, not known.
