# MAX-FLIGHT-1: flight capture for 64 lists in flight (2026-11-30)

Branch `exp/max-flight` (worktree `build-max-flight`, from `exp/max-batch4` 9464a134c). Built as the design in MAX-FENCE-1 s3,
behind one live switch, default off. No exe built, nothing run, not pushed. Tests: see "Tests".
Kit: GDKX 10.0.26100.9661, `[kit-dir:52e6d8ab]`, docs under
`[kit-docs-root]/` (below: `KIT\`).

## 1. The console contract (kit; in my own words, with paths)
- **The title owns reuse.** The runtime does not version memory for lists still on the GPU. The title must fence the end of GPU access
  and wait for that fence before it frees or reuses a resource (`[kit-ref:f1533fe9]`,
  "General differences", the bullet on destroying resources). A CPU map with no sync check (no-overwrite) gives no protection; the
  synced map kinds stall while the GPU still uses the resource; the kit tells titles to double-buffer what they update often
  (`[kit-ref:0238014e]`, "Default usage resources").
- **Engines are ordered only by fences.** The command processor's DMA can run a copy in sync or async with the engine that asked for it.
  Between engines, the only order is a fence value written at end of pipe or end of shader and a wait that polls memory
  (`[kit-ref:3f277511]`, packet list: RELEASE_MEM, WAIT_REG_MEM, DMA_DATA). The DMA
  engines are separate hardware that can copy any graphics memory (`[kit-ref:07f39388]`,
  DMA section). A DMA list orders itself against other engines with its own memory wait (`[kit-dir:af2cca15]\
  [kit-ref:b506c998]`). Command queues are not thread-safe (same
  differences page).
- **What follows.** On the console a DMA read that runs beside later graphics work reads whatever is in memory at that moment.
  Nothing hands it "the bytes as flight N left them". So our copy-queue landing fetch (RELAY_COPY=1) needs its own version of N's
  end. That is what the capture provides. It stays inside the contract: the title gets every byte after N's fence, and later
  flights' writes are not taken for N's.
- **Where the kit is silent:** it says nothing about a host keeping a CPU-side copy of GPU memory, and nothing about PC D3D12 rules for
  a copy queue reading a buffer that the direct queue is writing elsewhere. The capture uses the same pattern as the live fetch it
  replaces: a buffer read by the copy queue while the direct queue writes other bytes of it. The kit also gives no figure for how
  many lists a title may have in flight. MAX-FENCE-1 s1 (frame period 3) still applies.

## 2. What is built (every part behind `VICTORY_FLIGHT_CAPTURE`, live, 0/1/alt, default 0)
- **Switch:** `perf::FLIGHT_CAPTURE` (`set_switch flight_capture 1`). It acts only with the relay and `VICTORY_RELAY_COPY=1`.
  Arena: `VICTORY_FLIGHT_CAPTURE_MB` (64, 1-256), made at first use, together with a 1 MiB mapped result buffer. With the switch at 0
  nothing is allocated, the compare shader `CARD_COMPARE` is untouched (the capture is its own shader), and every branch is skipped.
- **Class (`Card::capture_until`, shadow.rs):** set for 1 s when `merge_under_writes` merges at least 1 run under a range that more
  than one flight in the air declared (`Flights::shared`). Also set when FETCH_CHECK finds a fetch "not what its flight ended with"
  (`torn::Check::done`). Only card copies can be set.
- **Plan (`card_before`):** for declared ranges of class copies, the lazy pick is off (every piece is compared). The plan reserves
  `want` slots, or the largest gap that is left (`flight::Arena`, first fit), plus one header counter.
- **Compare (`record_check`):** first a one-group dispatch clears the plan's counter. The existing UAV barrier then orders it
  ahead of the passes. Class ranges run `CARD_COMPARE_CAPTURE` (narrow or WIDE, not batched). Its hash and flag are the same as the
  compare's. A flagged piece takes a slot with an atomic add on its counter, while `index < cap`. All threads of the group copy the
  piece's hashed bytes into the slot. The capture dword is set to slot+1, or 0 for none.
- **Landing (`relay_card_back`):** plans are read oldest first (`flight::Sources`):
  - A newer capture of a piece replaces an older one.
  - A newer change with no capture means only the live side holds that end, so the piece is fetched live.
  - A newer "same" keeps the older capture.
  - The used slots shrink the plan's reservation.
  - The copy-queue fetch reads captured pieces from `arena[slot]`.
  - The merge runs behind the capturing plan's own `sent_as` (`land_card` runs are split by it). Title bytes sent later stay out.
  - FETCH_CHECK marks captured pieces as whole (`Check::exact`), which clears their suspects.
- **Release (`card_done`):** after the landing has merged. Order: the fetch waited for N's fence, and the landing waited for the
  fetch.
- **Frame line:** `flight capture per frame (VICTORY_FLIGHT_CAPTURE=x): plans P, pieces N (MB), overflow O, live-fetched-in-class L,
  plans given no room R, FETCH_CHECK suspects S; arena peak A of T MB`. It is printed just before the existing FETCH_CHECK line.

One deviation from MAX-FENCE-1 s3 step 4: there, `card_merge_relay` "runs unchanged". It does, but with the capturing plan's
`sent_as` per piece instead of the landing's maximum. Without that, title bytes sent between two landed plans would have been
merged over with the older capture's bytes. This is covered by test (d).

## 3. Tests (targeted)
- (a) `host::flight::tests::the_arena_gives_room_in_order_and_takes_it_back_only_at_release`, `a_shrunk_plan_frees_its_tail_and_keeps_its_counter`
- (b) `host::flight::tests::a_landing_fetches_the_newest_end_it_has`, `parts_come_from_their_slot_or_the_live_side_in_order`
- (c) `shadow::land_tests::the_class_holds_a_second_from_each_mark_and_never_a_pc_copy`, `shadow::relay_tests::ranges_of_more_than_one_flight_in_the_air_are_shared`
- (d) `shadow::land_tests::a_capture_merged_behind_its_sends_changes_only_what_its_flight_wrote`
- (e) `host::flight::tests::the_switch_is_off_by_default_and_needs_the_copy_queue`, plus `perf` registry test. Default off is by
  construction: the old shader constant is unchanged, and every new branch needs the switch, relay and RELAY_COPY.
- (f) `indirect::tests::warp_card_compare_captures_what_it_flags_into_the_plans_slots` (WARP, narrow + WIDE, skew 8, short last piece,
  overflow). It runs, and skips when there is no WARP. It is not `#[ignore]`, so that it is checked.
- Regression: `torn::`, `relay_tests::`, `card_tests::`, `warp_card_compare*`, `warp_batched_card*`, `warp_wide_card*`.
**Results (03:35):** 42 passed, 0 failed, 1 ignored (the old `hash_costs` measurement). The filters were `flight:: torn:: perf::
relay_tests:: card_tests:: land_tests:: warp_card_compare warp_batched_card warp_wide_card`, own target dir. `cargo check -p victory-gpu
--lib` (non-test) is clean: no warnings in the touched files. Commit **bbd79e3b4** on exp/max-flight.

**Found on the way: an old gap in the WIDE compare.** `VICTORY_COMPARE_WIDE=1` is on in the launcher. When a copy's start is not a
multiple of 16 bytes inside its 64 KiB piece, a hashed piece is 64 KiB + 16 bytes. The WIDE loop walks only 64 KiB from the widened
start. So a write to the last 16 bytes of such a piece is not flagged, and `torn::hash_wide` hashes bytes that the card did not
(a FETCH_CHECK false suspect). The narrow compare covers them. The capture copies the whole range in both builds. This is likely
rare: big title buffers are usually aligned. It is not fixed here because that is the old path. The WARP test uses skew 16 for WIDE
for this reason.

## 4. The judge (one run, about 6 min, then STOP-RUN)
- **Build:** this branch, exe as usual (not built here). Launcher = `Play-max-batch4.cmd`, plus `VICTORY_LATE_WAIT_LISTS_UNLOCK=1`
  (so the cap can go to 64 live) and `VICTORY_FLIGHT_CAPTURE=0` (live switch armed at off). Use a **warm** `cache-max-batch4`: the
  02:14 torn head was put down to cold pipelines, so a cold cache would muddy the eye verdict.
- **Spot:** (-2029.14, -5326.99, 5.98), camera held on the shop front, about 6-7k draws. Wait 30 s for streaming to settle.
- **Phases, 40 s each:**

  | Phase | `late_wait_lists` | `flight_capture` | Expected |
  |---|---|---|---|
  | A | 32 | 0 | baseline |
  | B | 64 | 0 | must stretch |
  | C | 64 | 1 | |
  | D | 64 | 0 | must stretch again |
  | E | 64 | 1 | |
  | F | 32 | 0 | |

- **Pass (all of):**
  - The user's eye: C and E clean, no stretched NPCs or heads.
  - "not what their flight ended with": 0.1/frame or less in C and E (from 2.5-9.9 in B/D).
  - Flight line: overflow 0 and live-fetched-in-class near 0 in C/E; pieces > 0, which proves the class is being caught.
  - Lists in flight: C/E match B/D.
  - ms/frame at matched draws: C and E at least 4 ms under A and F.
- **STOP-RUN:** once C and D have both given their verdict. Stop at once on black or garbage meshes.
- **Readings:**
  - Clean but slow: report the arena peak and overflow, and raise `VICTORY_FLIGHT_CAPTURE_MB`.
  - Stretch in C/E with overflow 0 and suspects about 0: the landing path is not the cause. Keep cap 32, and the remaining suspects
    are STRETCH-CAP-2's.
  - Stretch with live-in-class > 0: the class was missed. The fix is to widen the class, not to judge the idea.
- **Lines to watch:** `flight capture per frame`, `fetched pieces checked per frame (VICTORY_FETCH_CHECK)`, the relay line
  (fetch waits), and the frame-rate line. Each phase gives its answer in its first 10-20 s.
