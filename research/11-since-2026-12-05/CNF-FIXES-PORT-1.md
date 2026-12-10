# CNF-FIXES-PORT-1 (user-approved 12-05)

Worktree `build-cnf-fixes`, branch `max/cnf-fixes` off b4ea9748c. Donor: CNF = gamingwithhomie/larp (GPL-3.0-or-later), read-only clone `ref\cnf-20261205` at f209756. Both donor commits are on a different codebase (`larp-gpu` / `larp-hle`); each was read, not cherry-picked. Labels: KIT / MEASURED / CODE / GUESS. Kit 10.0.26100.9661 (contracts in `docs\contracts`).

## Verdicts

| fix | donor | verdict |
|---|---|---|
| 1. enhanced-barrier GPU-owned title buffers | c2821e4 (gunvalk) | **PORTED**, switch `VICTORY_CNF_BARRIER_FIX` (default 0, not live), 2 of its 3 parts; the third was already ours (below) |
| 2. DirectStorage destination index | 9a25ae9 (yyc160) | **SKIPPED: our line does not have the bug** (evidence below). Nothing built. |

## Fix 1: c2821e4

**What CNF fixed (CODE, donor diff).** Three edits: (a) GPU-owned title buffers are made by `CreateCommittedResource3` / `CreatePlacedResource2` with initial layout UNDEFINED (`Host::owned_title_buffer`) instead of the legacy calls; (b) their global barrier "before a copy" goes from SYNC_ALL_SHADING to SYNC_ALL ("copies and uploads recorded outside the helper are now in the scope"); (c) "after a copy" access gains COPY_SOURCE (was COPY_DEST only). Stated reason: a copy destination that becomes a source inside one `ExecuteCommandLists`. Symptom in the donor: not stated beyond the message (stale or wrong bytes in a card-side copy; GUESS that it is the stretch/flicker class, unproven, see GIMZZY-1 row 3).

**Does our line have the same bug.**
- (b) and (c): **no, already stronger.** Our enhanced global barrier `wait_for_all` (`host/place.rs:290-325`) is SYNC_ALL to SYNC_ALL with ACCESS_COMMON on both sides (a superset of the donor's new values), recorded before and after every placed copy (`place.rs:421, 433, 446, 543, 605-608`); where enhanced barriers are absent it falls back to a UAV + aliasing null barrier. No `SYNC_ALL_SHADING` exists in our tree. Nothing to widen.
- (a): **partly.** Our card side of a title buffer's copy is made by `Host::title_card_buffer` (`host.rs`, callers `shadow.rs:936` via `card_room_for`, and `host.rs:9608` the hash buffers): in a heap of ours (`bufferheaps::place`, `CreatePlacedResource`, state COMMON) or `uav_buffer` (`CreateCommittedResource`, state COMMON). Both are legacy-state buffers, so implicit promotion and decay apply to them. Where we already guard the dest-then-source case: `place_copy` / `place_source` copy a same-buffer move through a `between` buffer with an explicit transition (`place.rs:428-436, 604-608`); the send path (`send.rs:1195-1330`) keeps explicit transitions. Where we do not: `place_copy` with `from.buffer != to.buffer` where `from` was an earlier copy destination in the same list (`place.rs:437`): no transition, we rely on the global barrier plus promotion. Whether that produces wrong bytes on the 5080 is **not shown** (U_Lim): the enhanced runtime translates legacy barriers and the global barrier has full sync scope; the donor's own symptom is not reproducible from here.
- So the port is a **precaution on the creation path**, not a demonstrated fix. It keeps one mixed-model hazard class (legacy promotion on a copy chain) out of the title copies; benefit unmeasured, cost unmeasured (enhanced buffers lose implicit promotion; the spec says legacy barriers on them are translated, "mixing can add overhead", `ref\api-docs\DirectX-Specs\d3d\D3D12EnhancedBarriers.md` "Interop with legacy ResourceBarrier").

**What was built** (commit 1, behind `VICTORY_CNF_BARRIER_FIX=1`, default 0):
- `Host::owned_title_buffer(size)`: `CreateCommittedResource3`, layout UNDEFINED, same description/heap/residency/mapped wait as `uav_buffer`; `None` without enhanced barriers (`host::enhanced_barriers`, Options12) so the legacy buffer follows.
- `bufferheaps::buffer_with` / `place_with` / `create_placed`: `CreatePlacedResource2` for `Kind::Card` only (GPU-owned); `Kind::Title` (CPU-visible, shared) keeps the legacy call.
- `Host::title_card_buffer` = `title_card_buffer_with(size, cnf_barrier_fix())`. Off: same calls in the same order as before (`bufferheaps::buffer` stays as the unchanged legacy entry and now forwards to `buffer_with(.., false)`; the legacy `CreatePlacedResource` argument list is unchanged).
- Counters `host::OWNED_ENHANCED[0|1]` (committed, placed): zero with the switch off; the positive control that the new path executes.
- Not wired: no change to any barrier (already ours), no other buffer kind (`uav_buffer` users, windows, shared buffers).

**Contract map.**

| rule | what the port does | status |
|---|---|---|
| GX-A4 (no GPU flush at a submission boundary; ordering between submissions only from fences, flushes, barriers the title records) | host-side creation API only; every existing fence/barrier stays; the title's own barriers are told as before | KEPT |
| GX-A5 (producer/consumer may overlap, caches not coherent without a barrier) | our host barriers (`wait_for_all`) unchanged; no ordering edge removed or moved | KEPT |
| GX-A30 (S: resource state across lists carried by the layer) | an enhanced-created buffer carries no legacy state across lists (UNDEFINED layout, no promotion/decay); our explicit legacy transitions on it go through the runtime's translation | SILENT; **UNPROVEN** for our `send.rs` transition pairs on an enhanced-created buffer: needs one card run with the debug layer on or one eye run before it is anywhere but behind the switch |
| LD-A1 (one copy; a GPU store changes title bytes in place) | which bytes the card copy holds and what lands in title memory is untouched | KEPT (no title-visible change expected) |
| CP-A25 (writes before the submit call are in what that submission reads) | no change to refresh, snapshot or send order | KEPT |
| GX-A10 (reuse of what the GPU uses only after a fence) | the buffer's lifetime, the heap hold, the bury ticket are untouched (`bufferheaps` retire logic unchanged) | KEPT |

Where a design rule of ours is stricter than the contract: "title wins, told after every piece": nothing here changes what the title is told.

**Default-on?** No. This is neither a crash nor a UB fix; the hazard is not shown to occur on our rig, the cost is unmeasured and the legacy-transition interop (GX-A30 row) is unproven. Default 0. MAX decides.

**Tests** (`host/cnffix.rs`, `bufferheaps/tests.rs`; single-threaded, a card; they `return` without an adapter, so a green with no card is NOT EXERCISED):
- `cnf_barrier_fix_is_off_by_default`
- `off_the_title_copy_is_made_by_the_legacy_calls` (counters do not move off)
- `on_the_title_copy_is_made_by_the_enhanced_call_where_the_card_has_it` (counter +1, size/flags of the buffer)
- `a_copy_destination_is_the_next_copys_source_in_one_submission` (A to B to C in one list, bytes arrive; a legacy-vs-enhanced failure of this is NOT reproducible on the 5080, so it is a behaviour test, not the must-fail case)
- `placed_card_buffers_use_the_enhanced_call_only_when_asked_and_only_on_the_card`
Must-fail evidence is the mutation table below.

(results, mutations, check line, exe: see the end of this file)

## Fix 2: 9a25ae9 (skipped)

**What CNF fixed (CODE).** Their streaming pager (`larp-gpu/src/pager.rs`, `State::written` / `give` / `settle`) frees a block of arena pages only if no DirectStorage read still writes it, and asks the scheduler (`dstorage::destination_in_flight`, registered as `IN_FLIGHT`) whether one does. That ask walked every unsubmitted, submitted and running request under the pager's allocator lock and the scheduler lock, per block reuse; with thousands of queued reads that is a lock-held O(requests) scan. The commit adds an indexed multiset of destinations (`destinations.rs`) kept from enqueue to completion/cancel, same overlap semantics. Symptom: stall/hitch while streaming (CPU, no wrong picture).

**Our line does not have the bug (CODE, grep over `crates/` at b4ea9748c):**
- No `pager.rs`, no streamed arena allocator, no `IN_FLIGHT` hook, no `destination_in_flight` / `address_destination`, no function in `dstorage.rs` that asks "does a read still write this range?" (`rg destination_in_flight|address_destination|IN_FLIGHT` over `crates` finds only the unrelated `texture/ahead.rs` counter and `watch.rs in_flight(block)` for puts).
- The only walks over requests in `dstorage.rs` are `Lanes::count` (`dstorage.rs:1054`, a sum of `reads.len()` per lane, per 5 s throughput line) and `start_in` (`:1092`, per lane, not per request). Neither asks about destinations.
- **No consumer exists** (no pager that hands memory on, no destination query). (Corrected after CNF-FIXES-REVIEW-1 P2-5: an earlier text said `lowprivate` `GATE` covers the hazard. It does not: `GATE` (`xmem/lowprivate.rs:136`) guards a different event, a mapping made private while a DirectStorage write is in flight, and is active only with `VICTORY_LOW_PRIVATE_WATCH=1`, default 0.)
- So a port would add an index with **no consumer**: dead code whose tests prove nothing about the title (reachability rule, CONDUCTOR). Classified: not an I_Lim of ours, there is no code path to fix; it would matter only if a pager with an in-flight query is ever ported (FULL-ARCH-1 lists none).

Contract: DS-A3 (completion order), DS-A12 (cancellation), DS-A23 (close drains) are the rules the donor's index had to keep; our scheduler is untouched, so all three stay as they are. DS-A10/WT-A20 (what a storage write does to the title's memory) untouched.

If MAX wants the index anyway (e.g. for a later pager port), it is a self-contained file (`destinations.rs`, 112 lines, GPL-3.0-or-later, differential test against a scan) that can be taken whole behind `VICTORY_CNF_DS_DEST`; that was not done because it would be unreachable. No switch `VICTORY_CNF_DS_DEST` exists in the tree.

## Results (resumed 12-05 23:1x after the acct-limit stop)

**Targeted tests** (MEASURED, 12-05 21:55, `cargo test -p victory-gpu --lib -- cnffix placed_card_buffers a_buffers_last_release --test-threads=1` through the lock): 6/6 pass on the 5080. These are not vacuous: mutation M1 below makes the "on" tests fail, so the adapter was present and the enhanced path executed.

**Mutations** (each applied alone, rebuilt, restored; 12-05 21:55-22:00):

| mutation | caught by |
|---|---|
| M1 `owned_title_buffer` always returns None | `on_the_title_copy_is_made_by_the_enhanced_call...`, `a_copy_destination_is_the_next_copys_source...` (2 FAILED) |
| M2 switch default on (`is_none_or(v != "0")`) | `cnf_barrier_fix_is_off_by_default` |
| M3 placed enhanced path for every kind (drop `kind == Kind::Card`) | `placed_card_buffers_use_the_enhanced_call_only_when_asked_and_only_on_the_card` |
| M4 off path still takes the enhanced buffer | `off_the_title_copy_is_made_by_the_legacy_calls` |
| M5 placed path ignores `enhanced` | `placed_card_buffers_use_the_enhanced_call...` |

5/5 caught. The must-fail case for the hazard itself (legacy promotion breaking a dest-then-source chain) is NOT reproducible on the 5080 (U_Lim); the chain test is a behaviour test, not a must-fail witness of the bug.

**check.py** (vs base b4ea9748c):
- First run 23:12: `launcher 56/1 NEW: game_folder_input_is_kept_and_the_default_is_game`. Cause: an uncommitted edit in the worktree, not ours (`play-coolfox/Play-mangrove.cmd` sets `GAME_IN` to a hard-coded local game folder instead of `%VICTORY_GAME_DIR%`; the test asserts that line, `apps/mangrove/tests/cmd_words.rs:136`). Other groups: shadow 180/0, replan 23/0, foxcopyup 4/0; hostpoolcount, ladder, cpuonly_count, blockcount, readcensus, refreshclass, coz = NO TESTS RAN (no observation, not a pass).
- Rerun of the launcher group with that file set aside (restored byte-identical afterwards, sha256 86852026...):
  `- 23:20 CHECK build-cnf-fixes 45082cbc0 vs base b4ea9748c: launcher 71/0; NO NEW FAILURES; log check-logs\20261205-232032-build-cnf-fixes.log`
- check.py's groups do not cover `host::cnffix` / `bufferheaps::tests`; those are covered only by the targeted run above.

**Exe** (MEASURED): `cargo build --release -p victory` through the lock (45 s), `W\rel045-dev2-check\cause-b1-rev\play-coolfox\victory-cnffix-A8FA6A6E.exe` (sha256 a8fa6a6e54ee3d0d...dcd09991; holds the switch name). Settings `my-settings-cnffix.txt` (CRLF) = `my-settings-ref-correct.txt` (the CORRECTNESS ARM: UNIFIED_BACK=0, LAZY_LAND=0, PACE_COUNT=1) + `VICTORY_CNF_BARRIER_FIX=1` + `VICTORY_CNF_DS_DEST=1`. The second line is inert: no code reads it (fix 2 not ported), kept only because the brief asked for both switches.

**Not run, not reviewed.** No game. Before any run: an independent review of 45082cbc0 (CONDUCTOR step 6) and the GX-A30 row (legacy transitions on an enhanced-created buffer: one run with the debug layer, or one eye run). What would answer it in a run: the `OWNED_ENHANCED` counters > 0 (the path executed) and no debug-layer barrier errors; frame time vs the ref-correct arm at matched draws.
