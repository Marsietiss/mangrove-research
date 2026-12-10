# TWIN-EXACT-2: heap twin sync with explicit ownership of two-writer argument parts (ARCH-6 role C)

2026-12-06, agent TWIN-EXACT-2 (Opus 5.5). No game run by me.
Branch `max/twin-exact2` (worktree `build-twin-exact2`, cut from integration 9c5ea1671). Switch: **`VICTORY_TWIN_SYNC_EXACT=2`** (new value, launch only). `0` / unset, `count` and `1` behave as before; `1` is kept as the reference.
Labels: MEASURED / CODE / GUESS. Limits: H_Lim / I_Lim / U_Lim.

## 0. Answer in one paragraph
`1` decided "the title wrote this byte" by comparing title memory with the last send. A title store of the value title memory already holds is invisible to that compare. Title memory never sees the card's writes in the twin. So a title reset of a card-written count (store 0 where title memory already holds 0) was never sent, and the counts grew until the card hung (MEASURED, run 20261206-204016: 22,366 -> 1,194,184 groups a frame, device removed 0x887A0006).
`2` hands ownership over explicitly, by fence order. The card owns the bytes it writes from the moment the flight is sent until it lands. At the landing, before the title is told anything (bottom-of-pipe writes, fence signals), the card's writes in argument parts are written into title memory and the record. From then on title memory holds the latest bytes. Any later title store, a same-value reset included, changes title memory and is sent at the next sync, in queue order (before the next host submission). Who wrote is decided by the fence order, never by a value. The compare only finds which bytes the current owner changed. Its blind spot, a store of the value the byte already holds, is then a store that changes nothing in any copy.

## 1. Ownership per population (ARCH-6 questions)
Population: **4 KiB parts of the heap twin that indirect executions read their records or counts from** (`note_arguments`, from `draw.rs` execute_indirect), placed in the twin (HEAP_TWIN=1), the title having sent them at least once (a record exists). This is the two-writer population: the title writes and resets records, and culls write counts into them.

| moment | owner of the latest bytes | what each copy holds |
|---|---|---|
| title stores, no twin-writing flight in the air | title (A) | A latest; the twin gets the changed runs at the next sync |
| sync before host submission S | handover title -> card, **event: the publish at queue position S** (CPU store into the GPU_UPLOAD twin before S is submitted; CP-A25 duty) | twin = A for every byte the title changed |
| flight S with declared shader writes into the twin is sent (`flight_numbered`, counted in the air BEFORE the card can run it) | card (C) for the bytes it writes; the title may not store them (GX-A10) | twin latest for card-written bytes; A stale there |
| S lands (fence passed), BEFORE any tell (`crate::host::landed` call ahead of `Late::Write` / `Late::Signal`, both in `settle` and `relay_land`) | handover card -> title, **event: the landing of S's fence**: `hand_back` writes every byte where twin != record and A == record into A and the record | A = twin for those bytes |
| title told (fence value / bottom-of-pipe write) | title | the title may now store; every store over a handed byte is a change, sent at the next sync |

The four ARCH-6 questions:
- Which representation owns the latest bytes: the table above. The card between a writer's send and its landing; the title otherwise.
- Which version each submission observes: S sees every title store made before S's submit call (sync before S, CP-A25), and every card write of earlier submissions on the queue (one twin, queue order).
- When card writes become visible to the CPU: at the landing of their flight, before the title is told (the same rule the relay keeps for other host copies: "title memory is complete before the title is told anything").
- When an old version may be reused: there is one version per copy (A and the twin). Nothing rotates. A record entry lives as long as its part has one.

Overlap cases (each has a test, sec. 4):
- **Title then card**: the title stores, then submits work that writes the same byte. The sync sent the store before the submission. The card's later write is handed to A at its landing. Final = the card's value, as on the console.
- **Card then title**: the card writes a count, the flight lands, the title resets it (same value as before the card's write). `2`: A held the card's value after the landing, so the reset is a change and is sent. Final = the title's value. `1` loses it (the bug).
- **Title store while a card write is in the air, other bytes of the same part** (the tree-vanish shape): the sync sends only the title's changed bytes. The card's count stays (the card owns it). It is handed to A at the landing.
- **The same byte by both while the card owns it**: the title broke GX-A10. The console promises nothing (LD-A15 SILENT). Rule here: the title's store wins. It is kept at the hand-back (A != record, so not overwritten) and sent at the sync. Counted as `conflicts`.

Where a value compare is still used, and why it does not decide the writer:
- At the hand-back (twin vs record): during the card's ownership only the card changes the twin. Our syncs, write-throughs and the hand-back update the record together with the twin. So twin != record names the card's bytes.
- At the sync (A vs record): after the hand-back only the title changes A (our hand-back updates the record with it). A same-value title store is then over a byte where A = record = twin, so not sending it loses nothing.
- Both hold only for stores that keep GX-A10. The case that does not is the conflict row, counted.

## 2. Contract map (docs/contracts, kit 10.0.26100.9661)
| rule | `1` | `2` |
|---|---|---|
| LD-A1 (one copy: a GPU store changes bytes in place; bytes nobody stores keep their value) | kept for bytes the title changes; card writes never reach A | kept: A gets the card's bytes at the landing; the sync never sends bytes the title did not change |
| CP-A25 duty (a submission sees every title write before its submit) | broken for same-value stores over card-changed bytes (run 204016) | kept: every title store after the tell is a change in A, sent at the sync before the next submission |
| CP-A25 freedom / GX-A10 (the title reuses memory only after a fence it waited for) | relied on | relied on: it is what makes the landing the handover point. Conflicts (a title breaking it) counted |
| GX-A12 / CP-A2 (the title learns completion from fences and bottom-of-pipe values the host tells after the card ran) | | the hand-back is placed before every tell of a landing (`settle`, `relay_land`) |
| LD-A15 (same byte by CPU and GPU while in flight) | SILENT | SILENT: our rule = the title wins, counted |
| our design rule "title wins" | | stricter than the contract only in the conflict row |

## 3. Code (CODE)
- `heap_twin.rs`: `Exact::Own` (`2`). The record per part (`Rec`) now carries a bit per byte: "last set by a hand-back". `send_part` under `2` reads title memory under the record's lock (a hand-back is wholly before or after it). It counts title stores over handed bytes (`over_handed`, the positive control), and in read argument parts the card-changed bytes A lacks: `card_owned` (a writer in the air) vs `unhanded` (none in the air: must be 0).
  - `declares` / `flight_numbered` / `landed` / `hand_back` / `hand_line`: the ownership machinery and its line.
  - `read_card`: streaming loads (SSE4.1, 64-byte lines) for every CPU read of the twin. `1`'s observer reads use it too (CPU-side only; not measured).
  - `indirect_groups` / `grown`: the growth warning.
- `shadow.rs` (`gpu_writes`, placed branch): under `2` a declared shader write into the private heap flags the `HostList` (`wrote_heap_twin`). One cached read otherwise.
- `host.rs`: `HostList::heap_twin_written` (reset with the list). `Flight::twin_writer`, set at both flight sites before the card can run it. `crate::heap_twin::landed(n)` before the tells in `settle` and `relay_land`. The growth watcher gets the indirect mesh groups per frame from the host frame line.

Lines (per second, with `victory_gpu::heap_twin=info`):
- `heap twin hand-back per frame (VICTORY_TWIN_SYNC_EXACT=2, TWIN-EXACT-2): <state>; landings of twin-writing flights L (writers W, in the air now I); argument parts of the last 8 frames H = read R + no record N + outside the spans O + unaccounted U; card bytes handed to title memory B in P parts; conflicts C; title stores over handed bytes, sent (positive control: the resets 1 lost) X; card bytes the title memory lacks at a sync: card-owned Y, UNHANDED (no writer in the air: must be 0) Z; hand-back T ms`
- The admission rule: `U` must print 0. State words: NOT EXERCISED (late wait off, or no twin-writing landing) / ARMED, NOTHING READ / OBSERVED.
- `TWIN HAND-BACK: ... not in title memory at a sync with no twin-writing flight in the air` (WARN, when Z > 0).
- `INDIRECT GROWTH: indirect mesh groups asked per frame G, k x the least of the last 10 s ...` (WARN; heap twin live, any mode; threshold 8x and at least 200,000; diagnostic, nothing is clamped: no contract rule allows changing what a record asks).
- The existing exact line still prints (mode `2`, same fields as `1`).

## 4. Tests (`heap_twin::tests`, on the write-watch Rig)
New, each with its must-fail or control half:
- `card_then_title_a_same_value_reset_is_delivered`: `2` -> twin 0, 1 byte handed, positive control 1. **Must fail under `1`**: twin keeps 8.
- `title_then_card_the_card_write_is_handed_to_title_memory`: title 5 sent before the submission; card 9 handed to A; no conflict; the next sync sends nothing over it.
- `a_title_store_while_a_card_write_is_in_the_air_keeps_both`: `2` -> card byte 0x77 and title byte 3 both in the twin, then handed. **Must fail under `0`**: the whole-part send reverts 0x77 (the tree vanish).
- `the_same_byte_by_both_the_title_wins_and_it_is_counted`: conflict 1, the title's 0x22 in A and twin.
- `a_landing_accounts_for_every_argument_part`: hot = read + no record + outside (unaccounted 0).
- `the_unhanded_observer_fires_without_a_hand_back_and_not_with_one`: `1` -> unhanded 1 (positive control of the observer); `2` after the landing -> 0; writer in the air -> card-owned 1, unhanded 0.
- `indirect_growth_warns_only_on_fast_growth_above_the_floor`, `the_exact_switch_parses_two`.
Results: see sec. 7 (filled in from `results\TWIN-EXACT-2\`).

## 5. Cost (the user's condition: no CPU read-back of the twin on the hot path, or say what it costs)
**`2` reads the twin back with the CPU.** It does so at each landing of a twin-writing flight, on the landing thread (relay or settle), before the title is told. So it delays the tells the title waits on.
- Population per landing: argument parts seen in the last 8 frames, with a record, inside the spans. MEASURED in run 204016 (mode `1` lines): argument parts known 1,992 at the shop. Argument parts the title wrote: ~250 a frame in the steady state 18:41:44-54, ~900-3,000 a frame during the growth.
- Read speed: MEASURED in run 204016, mode `1`'s plain copy: 6.0-8.3 ms for 64-87 parts = ~90 us per 4 KiB (~44 MB/s, TWIN-UPLOAD-1 agrees).
- At that speed, 250 parts = **~23 ms per landing (GUESS from the measured rate)**: not acceptable.
- `read_card` now uses streaming loads (whole 64-byte lines). How much that gains on this GPU_UPLOAD mapping is U_Lim: not measured. The line prints `hand-back T ms` and the exact line `twin reads ms`, which give it at the first run.
- If T stays in the ms, the next cut (I_Lim, not built) is role D on the card's timeline: a copy of the argument parts from the twin into read-back memory recorded at the tail of each twin-writing submission (the read-back pool, READBACK-POOL-1). The hand-back then compares cached memory: ~4 MB a frame of GPU copy, well under a ms (GUESS), and no uncached CPU reads.
- Memory: 512 bytes more per record (the handed bits; ~10 MB for the 1,992 + 44,544 parts of run 204016).
- Sync cost: as `1`, plus the title read under the record's lock.

**Which should be the base:** neither `1` nor `2` yet. `1` hangs the card (MEASURED). `2` is the correct one (CODE + tests), but its cost is unmeasured and may be tens of ms. Recommend a correctness arm first; the base waits for the hand-back ms (and, if large, for the role-D copy above).

## 6. The run arm for MAX (measured config Series X + host RT, as run 204016)
Arm: base2's switches with `VICTORY_TWIN_SYNC_EXACT=2`, `victory_gpu::heap_twin=info` in VICTORY_LOG, the same freecam flight to the shop (the growth started at 18:42:08 UTC). Profiler capture per the 22:38 rule (WPR or PIX) to place the hand-back's ms on the landing thread.
Lines that judge it:
- GO (correctness): `indirect mesh dispatches ... groups asked per frame` stays at the spawn's order (tens of thousands), no `INDIRECT GROWTH` WARN, no device removal. Hand-back line state OBSERVED, `unaccounted 0`, `UNHANDED ... 0`, positive control `title stores over handed bytes > 0` at the shop (the resets `1` lost).
- Tree vanish stays fixed: `TWIN SYNC KEEP` lines as under `1`; no vanish by eye on look-backs (TREE-VANISH-3 procedure, if eyes are on).
- NO-GO / stop: groups growing, the growth WARN, `UNHANDED > 0` (a writer not flagged, or parts older than 8 frames), or `hand-back` ms large enough to stall (read `hand-back T ms` and the frame time at matched draws). Large ms with correct counts = build the role-D copy, not a correctness failure.

## 7. Results / not verified
- Tests (MEASURED, through tools\lock, head 0363d5f6e):
  - `cargo check -p victory-gpu`: exit 0 (`results\TWIN-EXACT-2\check.log`).
  - `cargo test -p victory-gpu --lib heap_twin`: 65 passed, 1 failed (`results\TWIN-EXACT-2\test2.log`). The failure is `heap_twin_admission_obeys_effective_late_submission`, which already fails on integration (stale expectation, board STACK-RUN-1b; not touched). All 8 new tests pass.
  - The first run (`test.log`) caught a real bug: `hand_back` passed an empty range into `clip` for argument parts outside the twin and overflowed. Fixed in 0363d5f6e.
- No game run (I never launch). Whether the culls' writes are all flagged (shader writes declared through `Shadow::gpu_writes` on placed copies) is CODE. A write the declarations miss would show as `UNHANDED` (U_Lim until the run).
- The non-late path (`VICTORY_LATE_WAIT=0`) has no landing hook. There `2` acts as `1` and its line says NOT EXERCISED. I_Lim: the hook is not written there.
- A part whose first send happens after the card wrote it is sent whole (no record yet), as in every mode (pre-existing, counted `no record`).
- Merge note: LIVE-SWITCH-1 (`max/live-switch`?) makes this switch live and changes `Sent` (epoch per shard, `drop_all`). The merge must add `2` to its parse. Dropping records under `2` is safe: every part becomes a first send, whole, and the handed bits go with the records. But `WRITERS_IN_AIR` must not be reset.

## Sources used
- Code graph (CLI, `docs\graph\src-current\graphify-out\graph.json`): `shadow.rs::gpu_writes` (no callers in the snapshot; callers then found by grep in the worktree); every line re-read in the worktree.
- Notes: TREE-VANISH-3 (whole), C1-EXACT, TWIN-UPLOAD-1 brief + its ARCH-6 amendment, CONDUCTOR.md ARCH-6, LIVE-SWITCH-1 (merge overlap). graphify-notes not queried: the brief named the notes exactly.
- Contracts: LD-A1, LD-A15, CP-A2, CP-A25, GX-A10, GX-A12 (rule texts read).
- Run 20261206-204016 victory.log: the exact lines 18:40-18:42 (argument parts per frame, twin read ms, hazard) and the indirect groups lines; env read only through the redacting reader.
- Kit and Exa: not used. The question here is our ordering against rules already in the contracts (CP / GX / LD, from kit 10.0.26100.9661), and the read speed is measured in our own run. Not a new kit question.

## 8. Step A (MAX 23:58, user 23:55): `2` never acts as `1`; reachability; cost; merge with LIVE-SWITCH-1
User scope (verbatim, 23:55): EXACT=2 is a correctness arm only and, if it resolves the indirect corruption, the REFERENCE for the optimized implementation. Its CPU reads are not tuned further.

### 8.1 `2` with `VICTORY_LATE_WAIT=0`: a hand-back site of its own (no refusal needed)
- CODE: with late wait off every submission is synchronous: `Host::submit` waits for the fence, then copies back (`hand_back(&back)` of host copies), then makes the bottom-of-pipe writes that tell the title. The new call `crate::heap_twin::landed_sync(runs.iter().any(|l| l.heap_twin_written()))` sits right after that copy-back and before those writes. It hands back under `2` when a list of the submission (or a declaration since the last flight) wrote the twin.
- The same path also serves synchronous submissions made in late mode (`execute_sync_internal`, the present copy): they hand back there too.
- All landing sites now: relay (`relay_land`, thread `victory-relay`), settle (`Host::settle`, submitting thread or `victory-late-wait`), synchronous (`submit` after its wait, submitting thread). Each sits before the tells of its landing.
- No configuration with twin writes is left without a site that I can find: `VICTORY_TWIN_HOME=title` has no twin copy, so nothing to hand back. If one exists anyway, the reachability check below catches it.
- Test `exact_two_without_late_wait_does_not_act_as_one`: `2` through the synchronous site delivers the same-value reset (twin 0). Must-fail half: acting as `1` (no site) leaves the card's 8. The case "2 with late wait off behaves as 1" passed before this step and fails now.

### 8.2 Reachability (CONDUCTOR "Reachability and vacuous zero")
- Positive control at start: the first hand-back prints `heap twin hand-back reached (VICTORY_TWIN_SYNC_EXACT=2, positive control of the site): first at title frame F on the <site> (<thread>)`.
- Check: once a shader write into the twin has been declared (`declares`, title frame noted), and no hand-back ran within 120 title frames: a WARN every 10 s, counted:
  `EXACT=2 hand-back never ran: acting as VICTORY_TWIN_SYNC_EXACT=1 (title resets of card-written counts can be lost) ...`.
  The count is in the hand-back line (`never-ran warnings`). Test `the_never_ran_check_fires_only_when_unreached` (fires; not after one hand-back; not with nothing declared; not inside the window).

### 8.3 Cost, per frame, in the hand-back line
`hand-back cost: H hand-backs a frame (relay thread r, settling thread s, submitting thread synchronous y), T ms a frame summed, the most of one M ms this second; title-visible tells delayed by it T ms a frame (it runs before them); hand-back ever E, never-ran warnings W`.
- The delay of the tells equals the hand-back's own time: it runs on the landing thread before the bottom-of-pipe writes and fence signals of that landing (CODE). This is the number MAX measures in the correctness arm.
- Expectation, revised by TWIN-UPLOAD-1 sec. 1a (MEASURED, card test on the RTX 5080): 68 parts of the twin read with streaming loads in 0.139 ms (plain loads 4.43 ms). `2` reads with streaming loads, so ~250 parts ≈ 0.5 ms per hand-back (GUESS by scaling), not the ~23 ms of sec. 5 (which scaled the plain-load rate). Times hand-backs per frame.

### 8.4 Live switch: a fix made now
`landed` takes in-air writers out of the count whatever the switch says at landing time. With LIVE-SWITCH-1 a change of the value between a flight's send and its landing would otherwise leave `WRITERS_IN_AIR` high, which would turn the observer's `UNHANDED` into `card-owned` forever.

### 8.5 LIVE-SWITCH-1 (`max/live-switch` c6e90fe3b) against `max/twin-exact2`: exact conflicts and the resolution (MAX merges)
`git merge-tree` reports one file in conflict: `crates/victory-gpu/src/heap_twin.rs`. The places, and what to keep:
1. `use` lines (top): keep both. LIVE-SWITCH adds `AtomicU32` and `use crate::perf::Live;`. Mine needs nothing new there.
2. Declaration of `VICTORY_TWIN_SYNC_EXACT` (`launch_var!` -> `pub(crate) static TWIN_SYNC_EXACT: Live = Live::new(...)`): take LIVE-SWITCH's `Live` form, with the choices `&["0", "count", "1", "2"]`. Description text = mine (it names `2`).
3. `parse_exact` / `exact_mode` / `exact_of`: take LIVE-SWITCH's `exact_mode` (`exact_of(&TWIN_SYNC_EXACT)`). Keep my `Some("2") => Exact::Own` arm in `parse_exact`, and my `impl Exact { exact_sends, value }`.
4. `struct Sent` / `impl Sent`: LIVE-SWITCH's `epochs`, `held`, `index`, `shard_for`, `drop_all`, with the map value `Box<Rec>` (mine) instead of `Box<[u8; PART]>`, in `shards` and in `shard_for`'s return type. Remove my `fn shard`.
   - In `follow`: `self.shard_for(part, now)` (theirs), and the body `rec.bytes[...]` plus `set_handed(k, false)` (mine).
5. `send_part`:
   - The lock line becomes `let mut shard = t.sent.shard_for(part, TWIN_SYNC_EXACT.flips());`. Keep my order: title read before the lock except under `Own`, read after it.
   - The first send inserts `Rec::new()` (mine) and keeps `t.sent.held.store(true, Relaxed)` (theirs).
6. `hand_back`: replace `t.sent.shard(part).lock().unwrap_or_else(|e| e.into_inner())` with `t.sent.shard_for(part, TWIN_SYNC_EXACT.flips())`. A change of value then drops records before the hand-back reads them, so those parts count as `no record`, correctly.
7. `sync_run`'s Off branch: theirs (`t.sent.drop_all()`) unchanged. Mine does not touch it.
8. `exact_line`: theirs adds the `FlipMark` line after the main `tracing::info!`. Mine adds the never-ran check at the top and `if exact == Exact::Own { hand_line(&n, frames); }` after the main line. Keep both. They touch different lines; git may still mark the area.
9. Tests: no overlap (theirs are in `offset_census_tests`, mine in `tests`). Their test `a_change_of_the_switch_drops_the_records_of_last_sends` inserts `Box::new([1u8; PART])`: change to a `Rec` (`let mut r = Rec::new(); r.bytes = [1u8; PART]; r`). Their copy switch's choices may stay without `2`.
- Semantics of a live change into or out of `2`: records are dropped (theirs), so parts become first sends, whole. That revert of card bytes at the change is the same as the launch-time first send (pre-existing, counted `first sends`). In-air writers drain correctly (8.4).

## 9. v2 after the failed correctness arm (MAX 01:00, user 01:40): declared intervals, fence-ordered publication
Runs 20261206-212904 and -213224 (exe 989510c2a, `2` = a524ef5cf): both died in the opening cutscene. This section explains the fault, describes the fix, gives the four-case fixture, and labels what is still not range-accurate. Correctness only: no performance work on the hand-back beyond what the fix needs. Step B (value 3) waits for this fixture to pass and for a rerun of the arm.

### 9.1 The fault (CODE, with log lines)
a524ef5cf's `hand_back` ran at every landing of a twin-writing flight. It wrote into title memory **every byte of every argument part seen in the last 8 frames** where the twin differed from the record and title memory still held the record. Three kinds of byte in that set are not a landed title write:
1. **Bytes never sent.** A record starts zeroed (`Rec::new`). A first send of only part of a 4 KiB part leaves the rest at 0, and that 0 means nothing. Where the title holds 0 there and the twin holds an older image, v1 put the old bytes over the title's 0.
2. **Bytes that no landed flight declared**: twin bytes changed by any writer that is not a title shader write of the landing flight.
3. **Bytes of flights still in the air.** Every line of run 213224 says "in the air now 1". v1 read the twin while a later flight could be writing it, and showed that flight's bytes before its fence (GX-A12 / CP-A2 broken).

The value rule ("twin != record and title == record") was deciding who wrote. ARCH-6 forbids exactly that.

Lines from run 20261206-213224 (MEASURED):
- 19:33:21-23: ~6,300-7,800 argument parts read per landing window, 4,716-5,797 bytes handed a frame in 527-554 parts, 3.9-4.9 hand-backs a frame on the relay thread, 40.8-44.6 ms a frame.
- 19:33:23.80: WARN UNHANDED 2.1 bytes a frame (no writer in the air).
- 19:33:24.498: TWIN SYNC KEEP "116 bytes in 1 parts (first **0x3891f000**); flights in the air no".
- Then: `0xc0000005 at victory-image+0x4e9b54a (read 0xffffffffffffffff)`, **r15 = 0x3891ffe8**, r8 = r9 = 0xffffffff00000000.

The title faulted on data at 0x3891ffe8. That address is inside part 0x3891f000, the argument part the sync had just named as holding card-changed bytes, where v1 had been publishing for ~3 s. So an argument part shares its page with CPU-read title data (a pointer near the page end). CODE + MEASURED; the causal link is a strong GUESS. It is not proven which of the three kinds wrote the fatal bytes (U_Lim: the log has no per-byte record). All three are removed by v2.

Run 20261206-212904 died a different way: device removal after "the submitting thread was preparing a submission ... for 6098.1 ms" (RAM 725 MB free, process private 25,276 MB). The stall stacks (`logs\exact2b-stall-symbolized.txt`, dump 4) show `victory-submit` in `ID3D12Device::MakeResident` <- `host::resident` (host.rs:563) <- `upload_buffer_once` <- `send::prepare` <- `card_record` <- `submit_inner`. `victory-relay` is idle in its condvar and `heap_twin::ahead` is idle. **The hand-back is on no stack.**
- (1) Can the hand-back block the submitting thread for seconds? Not in v1: its only locks were per-part record shard locks, held for one 4 KiB part (CODE). In v2 the hand-back holds the book of flights in the air, so a submission waits for a running hand-back. That wait is now measured: "submitting thread waited for it N ms a frame" in the hand-back line. The hand-back reads only the declared bytes in argument parts (9.6).
- (2) Does `2` grow memory? MEASURED: 44,544 parts with a record = 174 MB (one record per 4 KiB part ever sent, the same as `1`). Bound: one record per sent part of the heap. `2` adds 512 B of handed bits per record (22 MB at that count), and v2 adds 512 B of known bits (another 22 MB). Low memory also shows in runs without `2`: run 211252 had 629 MB available, run 211906 717 MB. The 25 GB private is not the records. What it is: NOT KNOWN (U_Lim).
- (3) Why 550 parts a frame? v1's population was every argument part seen in 8 frames (~6,300-7,800 a frame read), not what the landing flights wrote. v2 reads only the landing flights' declared bytes in argument parts.
- (c) "steps 22.07 ms" on the submitting thread (run 213224). By the stack, `send::prepare` (card_record) is waiting in MakeResident under memory pressure. Same stage in runs 211252 and 211906: 3-9 ms (MEASURED, sampled lines). Nothing of `2` runs in `send::prepare` (CODE). Its work on the submitting thread is the book insert (`flight_numbered`) and the sync's reads under the record lock. Why steps took 22 ms in this run: NOT KNOWN (U_Lim). The Tracy capture MAX is running of the base config, or one of `2`, would answer it. No fix made here.

### 9.2 v2 rules (CODE: `heap_twin.rs` `landed` / `hand_now` / `hand_back` / `publish_part`; `host.rs` `HostList::wrote_heap_twin(at, len)`, `Flight.twin_writer: u64`)
- **Declaration.** `Shadow::gpu_writes` on a placed copy in the private heap (title root UAVs and UAV buffer views, `draw.rs`; title copies into placed copies, `place.rs` / `card_steps.rs`) adds `[at, at+len)` to the list's intervals.
- **Book.** A flight whose lists declared intervals gets a number and enters the book of flights in the air (`IN_AIR`, title addresses) before it can reach the card (`flight_numbered`, ahead of `submit`).
- **Publication, at the landing, before any tell** (relay, settle, and the synchronous site). The landing flights leave the book. Their intervals, minus every interval still in the book, are published. A byte is written into title memory only if all of these hold:
  - it is in an argument part and inside the spans;
  - the record **knows** it (a send, a follow or a publication set it);
  - the twin differs from the record (the bytes as sent);
  - title memory still holds the record.
  Each published byte sets the record and its handed bit. The book's lock is held across the publication, so no flight is numbered meanwhile: none can reach the card while the twin is being read.
- **Order (case 4).** A byte that a flight still in the air also declared is not published at an earlier flight's landing. It is published at the landing of the last flight that declares it. Rule kept: GX-A12 / CP-A2 (nothing of a submission is shown before its fence).
- **The sync under `2`.** A byte the record does not know is sent as changed (never left at an old twin value), and the sync's observer leaves it out. `1` is unchanged (the reference arm).
- **Admission (bytes, per frame).** declared = deferred to a flight in the air + outside the spans + not in an argument part + no record + never sent + as sent (the card did not change it) + conflicts (the title stored: title wins) + published + unaccounted. Unaccounted must be 0.
- **Observer.** Published bytes that title memory or the twin (re-read) do not hold as the card's value just after: must be 0. Positive control: a test where the twin byte moves between the read and the re-read.
- **Canary.** Title bytes of each published part outside the published bytes, compared before and after: must be 0. A title store in the same microseconds also counts, and the WARN says so. Positive control **in the shipping config**: at the first hand-back of a run, a planted stray byte in a part of our own. "caught N of 1" is in the hand-back line, with a WARN when it is not 1.

### 9.3 The four-case fixture (user 01:40), `heap_twin::tests`
v1 = a524ef5cf's hand-back, kept in the tests as `hand_back_v1` for the must-fail halves.

| case | test | v2 | v1 (a524ef5cf) | rule |
|---|---|---|---|---|
| 1 the card writes a subset of a declared range | `case1_the_card_writes_part_of_a_declared_range` | Only the card's byte. 2,048 never-sent bytes counted `never sent`, not published. An undeclared twin byte is not published. Canary 0 | **FAILS**: puts the stale twin byte 0x5A over the title's 0 (the crash shape), and publishes the undeclared byte | LD-A1 (one copy: the title's bytes are the title's) |
| 2 the title resets a card-modified value to its previous value | `case2_a_reset_to_the_previous_value` | After the landing: published, then the reset is sent (twin 0). Before the landing (same value): the card's value wins | **Passes** the after-landing order, like v2 (it also published 8). The must-fail half is `1` (the reset is lost, run 204016) | CP-A25 (sent before the next submission). Before the fence: GX-A10 forbids the store, so SILENT |
| 3 the title stores neighbouring bytes before the card completes | `case3_title_neighbours_before_the_card_completes` | Same dword, inside the declared range, and outside it: all kept, with and without a sync between. The card's byte published. Canary 0 | **Passes** (its value rule keeps bytes the title changed). The must-fail half is the whole-part send `0`, which reverts the card's byte | LD-A15 SILENT on neighbours (counted by the canary) |
| 4 two submissions write overlapping ranges before publication | `case4_overlapping_submissions_publish_in_fence_order` | At A's landing only A's own bytes (16 deferred). Nothing of B before B's fence. B's bytes at B's landing | **FAILS**: shows B's bytes at A's landing | GX-A12 / CP-A2 |

Also: `title_then_card_the_card_write_is_published`, `the_same_byte_by_both_the_title_wins_and_it_is_counted`, `a_landing_accounts_for_every_declared_byte` (unaccounted 0), `the_canary_and_the_observer_fire_on_planted_faults`, `the_book_numbers_and_lands_flights`, `the_unhanded_observer_fires_without_a_hand_back_and_not_with_one`, `exact_two_without_late_wait_does_not_act_as_one` and `a_live_change_keeps_the_hand_back_accounted_and_reachable` (LIVE-SWITCH-1; the dropped part is counted as no record and not published). `intervals_join_and_subtract` covers the interval arithmetic.

### 9.4 Still not range-accurate (labelled)
- **A declared range is a permission, not a write mask.** The card's actual writes are found by comparing the twin with the bytes as sent, so a card write of the value already there is not published. That is harmless: the title holds it. **I_Lim**: a GPU-side written mask would make this exact. C1-EXACT's typed-byte pass is the measured groundwork, not built for this.
- **A writer of ours that changes a declared byte of the twin in the same flight** (e.g. one of our own fills or refreshes into a range a title shader also declared) is published as the card's. The declaration is per list, not per writer. **U_Lim**: whether any of our writers does this in a placed copy is not established. The observer cannot see it (the bytes are consistent).
- **A same-value title store made after the card ran but before our landing** (up to tens of ms late in run 213224) is overwritten by the card's value. On the console the title's later store would win. It is only legal for the title after it was told of the fence, and the tell comes after our publication, so a conforming title cannot do it. A title that does it breaks GX-A10: SILENT. **I_Lim**: there is no per-byte title store epoch. The write watch is per page and reset by the sync.
- **Card writes not declared through `gpu_writes`** are never published. The sync's observer counts them as UNHANDED (WARN). In run 213224 they were the "KEEP, flights in the air no" lines.
- **Argument parts only.** Card writes in other parts of the twin never reach title memory, as before `2`. That is a separate population.

### 9.5 Cost (CODE; MEASURED after the rerun)
Per landing: one book lookup, then the declared bytes in argument parts. For each part that holds declared bytes: one streaming read of those bytes, a 4 KiB title snapshot and compare (the canary), and a re-read of the published runs (the observer). v1 read every argument part of 8 frames at every landing. The cost appears in the hand-back line (ms a frame summed, the most of one, and the submitting thread's wait for the book). Step B (value 3) moves the twin read to fence-ordered GPU copies.

### 9.6 Merge
`max/live-switch` e2ef7b00b (which contains a524ef5cf) is merged into `max/twin-exact2`, so this branch merges after it. Two hunks of heap_twin.rs conflicted:
- `hand_back`: kept v2, using live-switch's `Sent::shard_for(part, TWIN_SYNC_EXACT.flips())` for the records.
- live-switch's test `a_live_change_keeps_the_hand_back_accounted_and_reachable`: rewritten for v2 (the book instead of `WRITERS_IN_AIR`, byte admission).

host.rs merged clean. Value 3 is not added; LIVE-SWITCH-1's choices line is where it goes later.

### 9.7 Results (tests MEASURED; run NOT DONE)
`cargo test --release -p victory-gpu --lib heap_twin` through tools\lock (results\TWIN-EXACT-2\testV2.log): 78 passed, 1 failed. The failure is `heap_twin_admission_obeys_effective_late_submission`, which fails on integration too and is not touched here. All of the following pass:
- the four cases (case1..case4, with v1 failing cases 1 and 4);
- the canary and observer controls, the book, the declared-byte admission;
- the live-change, same-byte, title-then-card, unhanded and no-late-wait tests.

Queued: `max/twin-exact2` 85a241795, which contains live-switch e2ef7b00b. The first compile failed on a name clash (`joined`); it was renamed `sorted_joined`.

Still to verify by MAX's rerun of the same arm (exact2, Series X + RT):
- the hand-back line: OBSERVED, unaccounted 0, OBSERVER 0, CANARY 0, positive control caught 1 of 1;
- no title crash past the opening cutscene;
- indirect groups flat;
- hand-back ms and the submitting thread's wait for the book.

### 9.8 Producer-fence check against Project Americas M5/M6 (external, Zeo; CLAIM on their rig, used as a checklist only)
Their rule: the CPU sees GPU-written bytes only after their actual producer has finished. The wait must be on the matching fence, never an unchecked event wait, elapsed time or an unrelated fence. Our sites (CODE, file:line on max/twin-exact2 after this fix):

| site | whose fence | wait result checked | verdict before | now |
|---|---|---|---|---|
| relay worker, `host.rs` `relay_worker` (~7700): decides what lands | each flight's own value on the host fence (`landable(fences, GetCompletedValue())`); the wait's return is never taken as done, the value is read again; u64::MAX -> fail | yes | YES | unchanged |
| v2 hand-back at the relay landing (`relay_land` -> `heap_twin::landed`) | runs only for items the relay worker found landable: the producer (the flight that declared the write) passed its fence on the host queue; title shader writes and title copies into placed copies run on that queue (`submit`, `execute_own_marked`) | via the worker | YES | unchanged |
| settle, `host.rs` `Host::settle` (~12230) -> `hand_back` + `heap_twin::landed` (Site::Settle) | the last flight's value on the host fence | **NO**: an arming error (`SetEventOnCompletion` Err) only logged a warning and the flights were landed unwaited; after the wait, neither the `WaitForSingleObject` return nor the completed value was checked (only `GetDeviceRemovedReason`) | **DEFECT** | fixed: `wait_fence` loops until `GetCompletedValue() >= submitted`, u64::MAX ends it and falls to the removal check |
| synchronous submit, `host.rs` `submit` (~13500) -> `hand_back` + `heap_twin::landed_sync` (Site::Sync) | the submission's value on the host fence | **NO** outside pool views: an arming error warned and continued; the wait's return was not checked (pool views alone checked both) | **DEFECT** | fixed: when the Signal succeeded, waits until the value passed before anything after it reads card bytes |
| relay copy-back fetch, `host.rs` (~11165, copy queue and direct queue) | its own fetch fence and value (`sent`), signalled after the copy list on the queue that ran it: the matching fence | **NO**: a failed `WaitForSingleObject` or a spurious event read the readback buffer before the copy ended | **DEFECT** (the same class as their 7070ea8 fix; it is not v2's path) | NOT in this branch: owned by UPLOAD-FENCE-FIX-1 (sec. 9.9) |
| v2 reads of the twin (`publish_part` via `read_card`) | CPU reads of the GPU_UPLOAD twin, only inside the landing sites above | through those sites | YES once the two defects above are fixed | — |

Which fence is the producer's: each flight is numbered in the twin's book before `submit` and carries its own host-fence value; the hand-back runs at the landing of exactly those flights, never on another queue's fence, a timeout or a frame count. The copy-queue fetch is ordered behind its producers because it is recorded only for flights already landed (`ahead = 0` on the copy queue) and waits on its own fence.

**Torn fetch** (bytes read while a later flight writes the same range). v2 PREVENTS it for declared writers: the book's lock is held across the hand-back, so no flight can be numbered (and so none can reach the card) while the twin is read, and bytes that a flight still in the air declared are not read for publication at all; they are published at the landing of the last flight that declares them. That is a stronger guarantee than detect-and-repair for declared writers. It is WEAKER for writers not in the book (card writes not declared through `gpu_writes`, and any writer of ours): v2 only DETECTS them, by the observer re-reading the twin after the publication (`off_card`, WARN), and it does not repair them. U_Lim: whether such a writer exists in a placed copy is not established. The relay copy-back path has its own detection (`torn::Suspects`, VICTORY_FETCH_CHECK) and is unchanged.

**Step B (value 3), the dependency rule.** Each GPU copy of twin bytes into a read-back pool buffer is recorded on a queue AFTER its producer. Two ways count: on the producer's own queue, behind the producer's lists; or on the copy queue, behind a `Wait` on the producer's fence value. Neither elapsed time nor an unrelated fence may stand in. Completion is the copy's OWN fence value, on the queue that ran the copy, read with `GetCompletedValue() >= value` after every wait (`wait_fence`); u64::MAX means device removed and never counts as done. A pooled buffer is reused only after its copy's fence passed and the CPU read ended (GX-A10). Bytes that a flight still in the air declared are not copied for publication (the same book rule as v2). Tests, each with a case that must fail:
- (a) the copy for flight N never returns flight N+1's bytes (a fake producer writing after N's fence; the must-fail case is a copy recorded without the producer wait);
- (b) no tell before the copy's own fence (a fence that passes late; the must-fail case is waiting on the producer's fence only);
- (c) a pooled buffer is not reused before its fence;
- (d) a wait that returns early or fails is not taken as done (`a_fetch_waits_for_its_own_fence_value_not_the_wait_return` is the template).

Test added for the fix: `host::relay_tests::a_fetch_waits_for_its_own_fence_value_not_the_wait_return`. It covers an arming that fails once, a wait that returns before the value passed, and device removal. Its must-fail half is the old single wait landing at value 3 < 5.

### 9.9 Run 20261206-221132 (arm exact2c, v2 = 85a241795 on 4adce7609): a deadlock of v2; fixed (v2.1)
**What MAX measured**: 3 of 3 launches failed. The title's hang watchdog fired in the cutscene (main loop stalled ~30 s). Hand-back line at 20:12:38: declared 249,372,591 B a frame = deferred 66.4 M + not in an argument part 173.1 M + as sent 9.87 M + published 5,821 + unaccounted 0; OBSERVER 0; CANARY 93.8; positive control 1 of 1. **Cost**: 26-38 ms a frame summed on the relay thread (`victory-relay`; 2.7-3.2 hand-backs a frame, the most of one 37-47 ms). The submitting thread's wait for the book was 0.000 ms. The settling and synchronous sites did not run.

**The stall (stall stacks, dump 2, symbolized with the pdb of the exe the run used, victory-integration-4adce7609.exe, sha a3514c2c...; `logs\exact2c-stall-symbolized.txt`)**:
- `victory-relay`: `Mutex::lock_contended` <- `heap_twin::hand_now` (heap_twin.rs:4522 on 4adce7609, i.e. inside `hand_back`, a record shard lock) <- `landed` <- `relay_land` <- `relay_worker`. It **holds the book** (`IN_AIR`, taken in `landed`).
- `victory-heap-sync` thread of `ahead`: `Mutex::lock_contended` <- `sync_run` (3691, `send_part` inlined) <- `sync_joined` <- `sync_now` <- `ahead`. It **holds a record shard lock** in `send_part` and waits for the book in `writers_in_air()` (the sync's observer).
- `victory-submit`: `relay_progress::wait_done` <- `line_wait` <- `wait_for_other_writers` <- `submit_inner`. It waits for the relay, so the title's frame never ends and the watchdog fires.

So it is a **lock-order inversion I introduced in v2**: the book then a shard (hand-back) against a shard then the book (sync observer). CODE + stacks: proven. The earlier runs' failures (crash 213224, stall 212904) were a different code (v1).

**Fix (v2.1)**: the flights-in-the-air count is an atomic kept beside the book (`AIR_COUNT`), so no reader takes the book's lock. Lock order, written in the code: the book, then ARG_PARTS, then a shard; never the reverse. Test `the_in_air_count_never_takes_the_book_lock`: with the book held, the count returns; the must-fail half is the old form (the book's lock), which does not return within 300 ms.

**Canary 93.8**: v2 writes title memory only through `copy_nonoverlapping` of the published runs (CODE). So the 93.8 bytes a frame were bytes outside them that changed during the publication window, written by the title or by another writer of title memory (the landing helpers, `VICTORY_LAND_ON_HELPER=1`). It is a false positive by construction, not a leak (CODE; not proven per byte from the log). Fix: a changed byte that now holds the **twin's** byte is the shape of a stray write of ours and is counted as CANARY (must be 0); any other value is counted apart as "title stores meanwhile". The positive control now plants a twin byte. Test `the_canary_tells_a_stray_write_from_a_title_store`; its must-fail half is the first canary counting the title's store.

**The 249 MB walk**:
- 173 MB "not in an argument part" costs one `ARG_PARTS.range` per interval, no reads.
- 66 MB "deferred" was found by `subtract`, which was O(intervals x intervals in the air) (CODE). It is now one pass (`subtract_matches_the_first_form` checks it against the first form).
- The reads are the 9.87 MB a frame of declared bytes in argument parts that hold the bytes as sent: twin streaming reads (~2 GB/s on the 5080 by TWIN-UPLOAD-1's numbers, so ~5 ms a frame GUESS), plus the canary snapshots.

The reads are already proportional to declared bytes x argument parts, not to the declared range. Making them proportional to the argument bytes the indirect executions read (record ranges, not 4 KiB parts) is **I_Lim**: ARG_PARTS keeps parts, not ranges. Step B (value 3) removes these CPU reads instead. The relay thread pays the cost; the hand-back line reports it after the rerun.

**M5/M6 (sec. 9.8) folded in**: the settle and synchronous-submit fence checks are in this branch (`wait_fence`). The relay copy-back fetch fix is **taken out of this branch**: MAX gave the same site (host.rs ~11194/11211, found by AMERICAS-REVIEW-1) to UPLOAD-FENCE-FIX-1, and two versions of one fix must not be carried. That agent may reuse `host::wait_fence`.

## 10. Run 20261206-224641 (arm exact2d, v2.1 in c8e6f3821): deadlock gone, title crash at the same site as v1 (v2.2)
**MEASURED (MAX + log)**:
- No stall. The hand-back first ran at 20:47:45 UTC; the run went on ~55 s. Last line: unaccounted 0, OBSERVER 0, CANARY 0 (control 1 of 1), conflicts 0, published 17,158 B a frame in 265 parts; declared 629 MB a frame, 446 MB of it deferred; title stores meanwhile 377.7.
- WARN UNHANDED 81.4 B a frame.
- 20:48:40: `0xc0000005 at victory-image+0x4e9b578 (read 0x0)`, r15 = **0xb77ffe8**, r8 = r9 = 0xffffffff00000000, rbx = rdx = 0x184.

**The same title code as v1's crash** (run 213224: +0x4e9b54a, read 0xffffffffffffffff, r15 = **0x3891ffe8**): frames #1-#3 are identical (+0x4e9b4bf, +0x4a4a, +0x4d9f49c) and r8/r9 are the same. This site appears in no other run log of the rig (grep over `rel045-dev2-check\*\bvh-runs\*\victory.log`: only these two runs, both EXACT=2). MEASURED.

**Where r15 points** (MEASURED from each run's heap lines):
- Run 224641: heap at 0xac00000, so 0xb77ffe8 is offset 0xb7ffe8.
- Run 213224: heap at 0x37400000, so 0x3891ffe8 is offset 0x151ffe8.

Both lie in the heap part at offset 0xb00000 + 27 MiB, protect 0x8404, class **GPU read-only**, and both are exactly 0x18 bytes below a 64 KiB boundary: title CPU data (a structure the title walks), not GPU work. The run's KEEP lines (card-written argument bytes) are all at offsets >= 0x5500000 (the noncoherent part). So the title's GPU-written argument population and the crash bytes are in different classes.

**Cause (CODE + MEASURED + contract; the per-byte write is not logged, so the last link is a strong GUESS)**: v1 and v2.1 publish card bytes of declared intervals in argument parts whatever the memory class. In GPU read-only memory, **MEM-A29** says a conforming title has no GPU store and such pieces never need landing; CP-A23 says a GPU write there has no promised outcome. A card byte there that differs from what was sent is therefore not the title's GPU result. Publishing it puts it over the title's CPU data. Two runs crashed reading a pointer from that class at the same title site; the same exe without EXACT=2 ran the same pose before and after (MAX).

**Which writer**: NOT NAMED (U_Lim). Candidates:
- a title UAV / copy declared over a range that includes GPU read-only pages (the declaration is the view's range; on the console the GPU's stores there are a violation with no promised outcome);
- a writer of ours into the twin there.

v2.2 logs each call site whose declared write reaches GPU read-only memory once ("TWIN-EXACT-2: a shader write declared at ... reaches N bytes of GPU read-only memory ... declared at <file:line>"). `draw.rs:3040` would be root UAVs, `draw.rs:7066` UAV buffer views, `host/place.rs:440` title copies into placed copies, `host/card_steps.rs:1818` card steps. **The run that names it**: the same exact2 arm on v2.2; the WARN lines give the site, address and length.

**UNHANDED 81.4**: MAX's hypothesis is that these are card-written argument bytes the title must see but no landed flight declared. NOT ANSWERED from this log (U_Lim): the observer did not split by class or writer. v2.2 splits it: "UNHANDED ... of which in GPU read-only memory". The WARN now fires only for the writable part. If the writable part stays above 0 on the rerun, those are undeclared card writes in writable memory. The next rule would then be to publish the twin's changed bytes of argument parts that the landing flights' **indirect executions read** (the record ranges `note_arguments` sees, per flight), not only the declared intervals. That is not built, because it is not yet shown to be needed.

**Fix (v2.2, CODE)**:
- `hand_back` never publishes bytes in GPU read-only memory (by `memclass::pieces`, the newest protection). They are counted as a new admission term: "GPU read-only (never published, MEM-A29)".
- The sync's observer counts card-changed bytes in GPU read-only memory apart (`ExUnhandedRo`).
- Declarations reaching GPU read-only memory are named per call site.

**Test**: `case5_gpu_read_only_memory_is_never_published`. A card 0 over the title's pointer byte at part + 0xfe8, in a GPU read-only range, inside a declared range: the title's byte stays, the writable byte beside it is published, and `gpu_ro` counts 0x100. The must-fail half: without the class rule (v2.1) the card's 0 lands over the pointer. Cases 1-4 still pass.

**Memory (MEASURED)**: records 44,544 parts = 174 MB (+ 2 x 22 MB of handed and known bits = ~218 MB), the same count as in the v1 runs. Available memory fell to 383 MB here, but runs of the same exes **without** EXACT=2 that evening fell to 32, 33, 71, 119, 121, 356, 475, 487 and 559 MB (runs 223717, 223253, 220746, 221955, 215158, 222653, 225746, 225301, 221343). Unrelated to `2` beyond its ~218 MB.

## 11. Run 20261206-232116 (arm exact2e = base + FETCH_CHECK=1 + AHEAD_CONFIRM=1 + EXACT=2, v2.2 in 95a2e17f2): canary 8.7-28.8, title fill off the heap's end (v2.3: diagnostics)
**(1) The canary's bytes.**
- MEASURED: the CANARY fired from the cutscene's start (21:22:21, 13 host syncs a frame), at 2.8 then 13.2 / 16.9 / 28.8 / 14.4 / 8.7 / 8.7 a frame. In the same lines: title stores meanwhile 223-420, OBSERVER 0, unaccounted 0. The positive control caught 1 of 1.
- The log has counts only: no address, part or writer. **Which bytes is NOT KNOWN from this log (U_Lim).**
- CODE: the v2.1/v2.2 canary counts any title byte outside the published ones that changes across a hand-back to the twin's value. Two legitimate events have that shape:
  - (a) a title store of a value the twin already holds: a store back to the value last sent, or a byte that coincides, e.g. 0;
  - (b) a write-through of ours (`heap_twin::wrote_through`: a title buffer copy done on the CPU, `host.rs` ~15608). It writes title memory, then copies it into the twin **outside the shard lock**, and only then lets the record follow (`Sent::follow` waits for the shard my publication holds). Inside the window the byte is title == twin != as sent: the canary's shape, but our own legitimate copy.
- So the canary is **not proven a true positive**. It is not proven false either: the relay copy-back, the read-back pool, land-changed and the fetch check's second fetch write title memory too. Whether any of them reaches heap-twin parts is not checked (U_Lim). Why v2.1 read 0 over its whole run is NOT KNOWN: a different scene (v2.1 died before this cutscene's heavy part, 13 syncs a frame), or one of the merges.
- **v2.3 (CODE, this hand-back)** splits it:
  - CANARY now counts only a byte where the twin is NOT the byte as sent (the card's work reaching title memory unpublished: must be 0);
  - a new term counts stores back to the value as sent;
  - the WARN gives the first 6 card-shaped bytes of each second: address, heap offset, title before/after, twin, as sent, inside/outside a declared range, and **how many write-throughs of ours began during that hand-back** (non-zero = candidate (b)).

**(2) The crash.**
- MEASURED (disassembly of `victory-image-b99f876b74d4a77f.dll` around +0x25d8912, cache-0.4.5\images):
  - The title loops over objects (`[rsi+r13+0x10][rbp]`). For each it reads a descriptor pointer `r15 = [obj+0x60]` and a count `[r15+0x40]`. It computes `r12 = round(count * xmm6)` and fills r12 dwords at the cursor r14 (`vpmaskmovd [r14+rax*4]`), then advances r14 by r12*4.
  - At the fault: r12 = rcx = **0x2df6380 (48.2 million dwords, 193 MB)**, r14 = 0x309c2a2c, r15 = **0x30aa3880**, rax = 0x154f570. The store reached **0x35f00000 = the heap's end** (0x2a600000 + 185 MB): nothing is mapped there.
  - r15 and r14 are both in the heap's **noncoherent part** (offset 0x64a3880; the part from 0x5500000 holds the KEEP lines' argument parts, card-written).
  - So the title took a fill length of 48 M from a dword at **0x30aa38c0** in heap memory the card writes. That is the shape of a GPU-produced count read by the CPU that is wrong or never reset (the EXACT=1 failure shape).
- Whether that dword was put there by our publication, by a writer of ours, or is a card count the title's reset never reached is **NOT KNOWN (U_Lim)**: the log names no part.
- **v2.3:** each record stamps its last publication (title frame, byte range, count). At a fault the write watch passes on, the faulting thread's registers that point into the heap are described: part, class, argument part or not, last publication, and the dwords from the register on where title / as sent / twin differ (+0x40 always shown). The next crash names whether [r15+0x40] was published by `2`, card-changed and unpublished, or title-written.

**(3) v2.2's rule vs the other differences.**
- CODE: v2.2 changed only GPU read-only bytes: never published (`hand_back` subtracts `memclass::pieces` GPU_RO). Sends are unchanged; the new counters are observers only. The crash's inputs (r15, r14) are in the **noncoherent** part, where v2.2 publishes exactly what v2.1 did. So the v2.2 rule cannot have changed those bytes directly (it could change title control flow only through GPU read-only bytes it now leaves alone: GUESS, unlikely).
- MEASURED (switch lines of every series-x run 20:32-23:27 in `R\bvh-runs`): **every run with EXACT>=1 failed, every run without it survived**:
  - EXACT=1: 203238 crash +0x23cf683, 204016 hang;
  - EXACT=2: 212904 hang, 213224 crash +0x4e9b54a, 221132 crash +0x23cf683, 224641 crash +0x4e9b578, 232116 crash +0x25d8912;
  - 11 runs with FETCH_CHECK=1, 7 of them also with AHEAD_CONFIRM=1, 3 on 95a2e17f exes (230959, 231347, 231750, carrying b51c66e63 and 6b876c887): no exception, no hang.
- So FETCH_CHECK, AHEAD_CONFIRM, b51c66e63 and 6b876c887 **alone** are cleared. EXACT is necessary.
- Not separable from this record: **every EXACT run also had FETCH_CHECK=1 (and RELAY_COPY=1)**, so an EXACT x FETCH_CHECK interaction is open. AHEAD_CONFIRM is texture uploads (`texture/ahead.rs`), not the heap sync.
- **The one separating arm:** the same exe as exact2e with **EXACT=2 and FETCH_CHECK=0** (everything else equal), on the v2.3 build so the canary and the fault note name the bytes.
  - It crashes or the card-shaped canary fires → the interaction is ruled out, and the v2.3 lines name the writer.
  - It survives the cutscene with card-shaped canary 0 → the fetch check's second fetch is the suspect.

**Step B** stays on hold. Nothing here is a scope change.

**Tests (v2.3):** `the_canary_tells_a_store_back_to_the_sent_value_from_a_card_byte` must fail on v2.2 (it counted both as the canary) and checks the publication stamp. The earlier canary / case 1-5 tests are unchanged. Result in the WORKBOARD line.
