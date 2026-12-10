# CNF-FIXES-REVIEW-1 (independent review of 45082cbc0)

Reviewer: Sonnet, 12-05 23:2x. CONDUCTOR step 6. Not the author; nobody told me it is good.
Reviewed: `git -C build-cnf-fixes show 45082cbc0` (max/cnf-fixes) against b4ea9748c, the author's note `W\CNF-FIXES-PORT-1.md`, the donor `ref\cnf-20261205` c2821e4 and 9a25ae9.
Nothing was built, run or changed in code. No cargo (C: low), no game.
Labels: KIT / SPEC (local DirectX-Specs mirror `ref\api-docs`) / EXA / CODE / GUESS.

Sources used, in the required order:
- Code graph: `graphify explain host.rs::title_card_buffer` (src-current). It lists only `card_whole` (host.rs:9608) as a caller. The graph is a snapshot and misses `shadow.rs:936 card_room_for`, so I grepped the worktree.
- Kit: GX-A30 (`docs/contracts/GX.md:44`). The kit graph (`[kit-dir:29a184b6]`) has `[kit-ref:9e5961b5]` "[REDACTED: kit quote]". It says, on the console, that the driver translates legacy barriers into enhanced ones underneath. These buffers are host-side buffers of ours and the title never sees them, so GX-A30 points to the PC rules.
- Exa (search words only): the enhanced-barriers spec, Learn's CreateCommittedResource3 page, the WDDM enhanced-barriers page, and the AsyncCommands spec. They agree with the local mirror quoted below.

## Verdict: **RUN WITH CHANGES**, and not as a run of its own

The switch is safe to run: off is byte-identical at the GPU-call level, and on changes no heap, flag, size, lifetime or barrier. But a run of it alone would buy nothing, for two reasons:
- (a) The run cannot see whether the path ran (P1-1).
- (b) On a driver with enhanced barriers, which the 5080 has, a buffer created either way reaches the driver as the same thing. The expected effect on the picture or frame time is nil (P1-3).

So: add the log line and the wiring test, add the debug-layer unit test, which answers GX-A30 without a game, and then stack the switch into a correctness-arm batch. Do not spend a 5-10 min launch on it alone.

## Q1. Switch off: is it byte-identical at every changed site? YES (CODE)

| site | off path | same as before |
|---|---|---|
| `bufferheaps::buffer` -> `buffer_with(..,false)` -> `place_with(..,false)` | same `on()` / `MOST` checks, same `HEAPS`, same ticket functions | yes |
| `create_placed(.., kind==Card && false, ..)` | the `if enhanced && ...` short-circuits before `enhanced_barriers()`, so no extra CheckFeatureSupport; then `CreatePlacedResource(heap, offset, desc, COMMON, None, made)`, the same argument list | yes |
| `place` (tests only) -> `place_with(..,false)` | as above | yes |
| `Host::title_card_buffer` -> `_with(size, cnf_barrier_fix())` | one env read in a OnceLock (no GPU effect); `buffer_with(..,false)`; the `if enhanced && ...` short-circuits; `uav_buffer` | yes |
| `MADE[4]/[5]`, `MADE[kind][0]` | counted at the same points | yes |

The only non-GPU difference is a nit (P2-4): `uav_buffer` is `#[track_caller]`, so with `entry_burst` level > 0 its site label moves from `title_card_buffer` to `title_card_buffer_with`. This is diagnostics only.

## Q2. Switch on

**Same heap type, flags, initial state, alignment, size and lifetime? YES, with one counting slip (CODE).**
- Committed (`owned_title_buffer`) compared with `uav_buffer`:
  - same as before: `HEAP_TYPE_DEFAULT`, `not_resident()` flags, residency wait (`resident` + `mapped`), and the description (`uav_desc1` = `uav_desc` field for field: BUFFER, Width max(1), ROW_MAJOR, ALLOW_UNORDERED_ACCESS).
  - changed: the initial layout is UNDEFINED instead of state COMMON. For buffers that is the same thing: the spec says legacy-created buffers "are treated as though they have an initial state of COMMON", and buffers may only use the UNDEFINED initial layout (SPEC D3D12EnhancedBarriers "Initial Resource State", "New Resource Creation API's").
  - also the same: `stale=false`, and ownership. It is the same `ID3D12Resource` handed to the same callers, so the bury, pool and retire logic is untouched.
- Placed (`create_placed`): `D3D12_RESOURCE_DESC1` is copied field for field from the same desc, including `Alignment`, and goes to the same heap and offset. The retire and hold logic in `place_with` is untouched, and so is reuse of a stale piece. The placed path is used only for `Kind::Card`. `Kind::Title` (CPU-visible, shared) stays legacy, which is right.
- Slip: on the committed fallback, `owned_title_buffer` adds to `MADE[4]/[5]` before it can fail. If the enhanced call fails, `uav_buffer` adds again, so one buffer is counted twice in the memory line (host.rs:1314). See P2-1.

**Does any barrier, transition or alias apply differently? At the driver: NO (SPEC + KIT; the driver part itself is a GUESS). At the debug layer: UNKNOWN (U_Lim).**
- Every barrier we record on these buffers stays the same:
  - `wait_for_all` (place.rs:290), the global barrier.
  - the legacy transitions in `send.rs` 1310/1319 (COPY_DEST -> write -> read on `shadow.buffer`) and 560/561 (COPY_DEST <-> COPY_SOURCE on the readback).
  - the `between` transitions in place.rs 432/606. Those apply to the scratch `between` buffer, which `title_card_buffer` does not make.
- The spec says legacy barrier DDIs are never called on a driver with enhanced barriers. Every `ResourceBarrier` is translated to enhanced barriers at the driver interface, and a buffer has no layout. So the driver gets the same barrier stream for a buffer created either way. The kit says the same of the console driver.
- My GUESS is that the creation DDI is the same too: a legacy buffer created in COMMON arrives as layout UNDEFINED. I did not verify that.
- Aliasing: no aliasing barrier names these buffers. Heap-piece reuse still waits for the bury or landed ticket (GPU done), which is unchanged.
- What can differ is validation. The spec allows legacy barriers on enhanced-created buffers ("Interop ... is supported"). It requires that a buffer without an explicit legacy state finish and flush its earlier accesses before a legacy barrier uses it, and it warns that mixing the two kinds of barrier on one resource "can introduce extra performance overhead".
- So `send.rs`'s `transition(shadow.buffer, COPY_DEST, ...)` on an enhanced-created buffer may draw a debug-layer before-state complaint where the legacy-created buffer drew none, or the reverse. That is U_Lim: nobody has run it.

**GX-A30: do our existing global barriers still cover buffers created this way? YES (SPEC, EXA).**
- GX-A30 (S) says only the PC rules apply, and resource state is per resource.
- Under the PC rules a global barrier "control[s] cache flush and synchronization for all indicated resource access types in a single command queue". It names no resource, so the creation API cannot take a buffer out of its scope.
- `wait_for_all` uses SyncBefore/After = SYNC_ALL. AccessBefore = ACCESS_COMMON, which the spec says "implies the set of all write-access types". AccessAfter = ACCESS_COMMON, which means any buffer-compatible access. That is the widest global barrier there is.
- Between ExecuteCommandLists, an enhanced-created buffer starts each scope in ACCESS_COMMON. That is the same as the spec's note that every buffer is implicitly COMMON at the start of each ExecuteCommandLists scope.
- So GX-A30 is **KEPT for cache coherence and ordering**. The only open part is the debug-layer validation of the mixed legacy transitions in `send.rs` (P1-2). That part is about whether we conform to the rules, not about lost bytes.

## Q3. Is the port faithful to c2821e4? Nothing needed was dropped. The author's barrier claim HOLDS, with one wording fix.

The donor diff (`larp-gpu` barriers.rs, host.rs, shadow.rs) has three parts:
- (a) It creates `owned_copy` (their GPU-owned title copy, pooled-placed or committed) with `CreatePlacedResource2` / `CreateCommittedResource3`, layout UNDEFINED.
- (b) `Wait::CopyBefore` sync changes from `[SYNC_ALL_SHADING, SYNC_COPY]` to `[SYNC_ALL, SYNC_COPY]`.
- (c) `Wait::CopyAfter` access-before changes from `COPY_DEST` to `COPY_SOURCE|COPY_DEST`.

**(b) is the donor's real ordering bug.** SYNC_ALL_SHADING is only the shader stages (SPEC "D3D12_BARRIER_SYNC_ALL_SHADING ... ALL shader execution"). So their pre-copy barrier did not wait for earlier copies or uploads. (c) closes a WAR hazard between a copy's read and the next write.

Our analogue of their helper is `place.rs` (`VICTORY_COPIES_IN_PLACE`, **on by default**, place.rs:56). It records `wait_for_all` (SYNC_ALL to SYNC_ALL, ACCESS_COMMON to ACCESS_COMMON) before every placed copy (:421, :605) and after it (:446, :608), and between the two halves of a self-copy (:433). That is a superset of the donor's new `CopyBefore` and `CopyAfter`, so **the author's claim holds (CODE)**. The donor's dest-then-source case is `place.rs:437`, a copy from one shadow's card buffer to another's with no transition. It is covered by the global barriers on either side.

There is one more cover the author did not name. Legacy `CopyBufferRegion` calls are serialized with one another ("all Copy, Discard and Resolve commands execute synchronously, with an implicit sync and flush after each command", SPEC EnhancedBarriers; AsyncCommands says only the new `Copy*Async` / `CopyBufferRegions` lose this). We use none of the async copy calls: `rg CopyBufferRegions|CopyResources|CopyTextureRegions` over `crates/` finds nothing. So a copy-to-copy chain is ordered in either creation mode.

**Consequence (P1-3):** part (a) alone does not change any ordering on our line. Its only possible effect is on validation and conformance: no promoted legacy state on buffers that only global barriers touch. The author's note calls it "a precaution, not a demonstrated fix". Expect zero difference in picture and frame time on the 5080.

**Scope differences (CODE), neither one dropped:**
- The donor applied (a) only to the title copy. Ours also covers the **hash buffers** in `card_whole` (host.rs:9610 `title_card_buffer` -> "hashes of their pieces"). That is harmless by the analysis above, but it widens the donor's scope and should be stated as such (P2-2).
- The donor's committed path uses `HEAP_FLAG_NONE`. Ours keeps `not_resident()` + `resident` + `mapped`, which is right for our residency rules.

## Q4. Tests

**Would the 6 targeted tests fail if the switch did nothing? NO (P1-1b).**
- Every "on" test calls `title_card_buffer_with(.., true)`, `owned_title_buffer` or `place_with(.., true)` **directly**. None goes through the production entry `title_card_buffer` or through `cnf_barrier_fix()`.
- Mutation S1: make `title_card_buffer` call `_with(size, false)`. All 6 still pass.
- Mutation S2: make `cnf_barrier_fix()` read a misspelled name or compare against `"true"`. All 6 still pass, because `cnf_barrier_fix_is_off_by_default` only asserts false.
- So the author's M2 catches "default on" but not "never on". The 5/5 mutation table does not include S1 or S2.

**The copy-chain test is not a witness of the hazard.**
- `a_copy_destination_is_the_next_copys_source_in_one_submission` records an explicit SYNC_COPY global barrier between the copies, and legacy copies are serialized anyway (Q3). It passes with legacy buffers as well.
- It "catches" M1 only through `.expect("b")` panicking on None.
- The author labels it a behaviour test, which is honest. It is not a must-fail case.

**Are the counters observed in the default config or only under test? ONLY UNDER TEST (P1-1a).**
- `rg OWNED_ENHANCED` finds writers in `host.rs` and `bufferheaps.rs` and readers only in `cnffix.rs` and `bufferheaps/tests.rs`. No log line, stats line or memory line prints them.
- In a game they are unobserved in every config. The author's "what would answer it in a run: OWNED_ENHANCED > 0" cannot be read.
- In the default config they are zero by construction: absence of observation, not absence of events.
- Reachability for the planned arm (`my-settings-cnffix.txt`): the **committed** path is reached, because `VICTORY_CARD_BUFFERS` is on by default (shadow.rs:385) and `card_room_for` -> `title_card_buffer`. The **placed** path (`CreatePlacedResource2`) is **not reached**: `VICTORY_CARD_BUFFER_HEAPS` is off by default (bufferheaps.rs:79/85) and not set in that file. It is exercised only under test (P2-3).
- The targeted tests return early without an adapter. M1 failing shows the adapter was present when the author ran them. check.py has no group for `host::cnffix` or `bufferheaps::tests` (the author says so).

## Q5. Was skipping fix 2 (9a25ae9) right? YES, but for the "no consumer" reason, not the lock

- **No pager (CODE, confirmed).** `ref\cnf-20261205\crates\larp-gpu\src\pager.rs` has `IN_FLIGHT` and `install(.., in_flight, ..)` calling `dstorage::destination_in_flight`. Our `crates/` has no `pager.rs`, no `destination_in_flight` and no `address_destination`. The only `in_flight` names are host.rs:18686 (the DRED breadcrumb text) and watch.rs:2564/2570 (puts). An index would have no reader, so it would be unreachable code (reachability rule). Skip is right; it is I_Lim-neutral, because nothing on our line needs fixing.
- **"lowprivate GATE covers the hazard" is overstated.** `GATE` (lowprivate.rs:136) is held shared by DirectStorage writes into pages (xmem.rs:1533, 1608, `PageWindow._gate` :1571). `make` takes it only with `try_write` and gives up after `BUSY_MS` (:401). But `gate()` returns `None` unless `any()` is true, and `any()` is set only with `VICTORY_LOW_PRIVATE_WATCH=1`, which **defaults to 0** (lowprivate.rs:45/53).
- GATE also guards a different event: a mapping made private while a write is in flight. It does not guard memory reused by a pager.
- So in the default config GATE covers nothing, and it does not need to, because we have no pager that reuses pages under a storage write. That leaves an ordering question for the title, under DS-A10 / WT-A20, not for us.
- Fix the wording in CNF-FIXES-PORT-1.md (P2-5).

## Findings

**P1-1. The new path is not observable, and its wiring is untested (vacuous-zero rule).**
- Sequence: launch with `my-settings-cnffix.txt`. No line prints `OWNED_ENHANCED`. The run log is the same whether the enhanced path ran 1000 times or never. Separately, S1 or S2 above pass all 6 tests.
- Smallest fix, three parts:
  - (a) Add `OWNED_ENHANCED[0]/[1]` to the existing memory/frame-rate line (next to `OWN_MADE`, host.rs ~17149). Also add one launch line: `VICTORY_CNF_BARRIER_FIX=<v>, enhanced barriers supported=<b>`.
  - (b) Split the parse into `fn cnf_barrier_fix_from(v: Option<&OsStr>) -> bool`, with tests for "1" -> on and "0" / absent / "true" -> off.
  - (c) Add one test through `title_card_buffer` itself. A child-process test with the env set works, or a `#[cfg(test)]` override of the OnceLock. It must fail under S1.

**P1-2. GX-A30: debug-layer conformance of mixed legacy transitions on enhanced-created buffers is unproven (U_Lim).**
- Sequence: switch on. `send.rs:1310` records `transition(shadow.buffer, COPY_DEST, UAV-write)` on a buffer created with `CreateCommittedResource3`, which has no legacy state. Its only "COPY_DEST" is implicit, from the copy in the same list.
- The spec permits interop but asks for earlier accesses to be finished and flushed before a legacy barrier. Whether the runtime or debug layer reports a before-state mismatch here is unknown.
- At the driver level the barrier stream is the same, so no lost bytes are expected.
- Smallest fix, with no game: one unit test, through the lock, with the D3D12 debug layer and an `ID3D12InfoQueue` storing errors. It records the `send.rs` sequence (copy into the buffer -> legacy COPY_DEST->UNORDERED_ACCESS -> dispatch-less UAV barrier -> ->COPY_SOURCE) on an enhanced-created buffer and on a legacy-created one, then asserts zero error messages for each.
- Must-fail control: a deliberately wrong StateBefore (for example RENDER_TARGET) produces an error. This answers GX-A30 better than an eye run.

**P1-3. The expected effect on our line is nil: do not spend a launch on this switch alone.**
- Our ordering already covers the donor's bug: `wait_for_all` is a superset of (b) and (c), and legacy copies are serialized. On an enhanced-barrier driver the creation call does not change what the driver sees (Q2, SPEC).
- A solo A/B would measure noise, against CLAUDE.md "every game run must buy real progress".
- Smallest fix: after P1-1 and P1-2, stack `VICTORY_CNF_BARRIER_FIX=1` into the next correctness-arm batch as a rider. Read only the new counter line (> 0) and the absence of new warnings. Do not judge frame time.

**P2-1. MADE double count on the enhanced fallback.**
- Sequence: switch on, `CreateCommittedResource3` fails, for example under a memory squeeze. `owned_title_buffer` has already added `MADE[4] += 1`, `MADE[5] += size`, then `uav_buffer` adds them again. The memory line over-reports one buffer.
- Fix: add after the call succeeds, or subtract on the `Err` arm.

**P2-2. Scope widened past the donor without saying so.** The hash buffers in `card_whole` (host.rs:9610) are also made the enhanced way. Harmless by Q2. State it in the note and the commit text, or pass `false` there to match the donor exactly.

**P2-3. The placed path is unreachable in the planned arm.** `VICTORY_CARD_BUFFER_HEAPS` is off by default and not in `my-settings-cnffix.txt`, so `CreatePlacedResource2` runs only under test. Either add `VICTORY_CARD_BUFFER_HEAPS=1` to the rider batch, or say that a run covers the committed path only.

**P2-4. Nits.**
- `enhanced_barriers()` duplicates place.rs's own `ENHANCED` OnceLock. Reuse one.
- With `entry_burst` > 0 the `#[track_caller]` site label of `uav_buffer` moves (diagnostics only).
- `my-settings-cnffix.txt` carries `VICTORY_CNF_DS_DEST=1`, which no code reads. Remove it so the run record does not claim a switch that does not exist.

**P2-5. Wording in CNF-FIXES-PORT-1.md, fix 2.** Replace "lowprivate GATE covers the hazard" with: "no consumer exists (no pager, no destination query). GATE guards a different event and is active only with `VICTORY_LOW_PRIVATE_WATCH=1` (default 0)."

No P0.

## What I tried and could not break

- Off-path identity at all four changed functions: same calls, same arguments, same order, no extra feature query (short-circuit).
- The on path changing heap type, flags, residency, description, size, stale flag or ownership: all the same as `uav_buffer` and `CreatePlacedResource`.
- Enhanced creation leaking into the CPU-visible `Kind::Title` heaps: blocked by `kind == Kind::Card && enhanced`, and the test covers it.
- A global barrier missing a buffer because of how it was created: global barriers name no resource; SPEC.
- A copy-to-copy chain on our line without ordering: `wait_for_all` sits on both sides of `place.rs:437`, legacy copies are implicitly serialized, and no async copy calls exist.
- Heap-piece reuse or alias with an enhanced buffer over a former legacy one: buffers need no metadata initialization, and reuse is still fence-gated by the landed and bury tickets.
- A fallback leaving no buffer: when the enhanced call fails, `None` leads to `uav_buffer`, and in the placed path to `Err`, which is handled as the legacy failure was.
- A port of fix 2 having a reader on our line: none (grep plus the donor's `pager.rs` structure).

## Not checked

- The DDI-level identity of legacy-COMMON and UNDEFINED buffer creation on NVIDIA (GUESS, spec-backed).
- Debug-layer behaviour (P1-2).
- That `CreateCommittedResource3` succeeds under the agility SDK version the release exe ships with. The author's tests passed on this machine's runtime.
- The author's 6/6 and 5/5 results, which I did not rerun (no cargo).
