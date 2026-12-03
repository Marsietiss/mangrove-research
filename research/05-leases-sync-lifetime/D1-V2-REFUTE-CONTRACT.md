# D1-V2-REFUTE-CONTRACT: D1-DESIGN-2 (dark magic) refuted — contract + data-loss lens (2026-12-02, MAX-agent)

Read-only apart from this file and one WORKBOARD line: no crate edit, no build, no cargo, no game, no card test, no post, no push. Not the author; the author's hope was not read; the other refuter's document was opened for its verdict line only after the findings below were formed, and none of them rests on it.

**Verdict: DO NOT BUILD (as written).**

Three P0 data-loss holes survive v2's text on the **default** relay path (`VICTORY_RELAY=2`), one of them even in the count stage, plus seven P1 text/test defects. Stage 1 (count only) is admissible only after P0-3 and P1-1/P1-2 are fixed, because P0-3 makes the count read *cheap* on exactly the plans the design must measure. The apply (stage 3 in v2's numbering) additionally needs P0-1 and P0-2 and P1-3/P1-4.

Sources, per source:

- **CODE**: `build-d1-log` at **aaaf0efff** (worktree read, every line below; the graph snapshot has no `d1log.rs` — checked, and the design says the same): `host.rs` 293-326 (`Card`), 2961-3123 (`LogWork`/`read_log`), 3137-3321 (`CARD_COMPARE`), 3343-3512 (`CARD_COMPARE_LOG`), 3693-3718 (`CardPlan`), 4377-4398 (`flagged_pieces` and its doc), 9453-9498 (`card_before`/`card_gather`), 9557-10173 (`card_record`), 10178-10232 (`card_results_low`/`card_done`/`card_log_read`), 10290-10668 (`relay_card_back`), 10859-11006 (`card_back`), 13728-13740 (`defer_gpu_write`), 14026-14037 (the project's `INDIRECT_ARGUMENT` idiom); `shadow.rs` 293-326 (`Card`), 1012-1071 (`SentRuns`), 1289-1322 (`CardSpan`/`card_span_of`), 1566-1589 (`merge_piece`), 5026-5054 (`gpu_writes` declarations), 7126-7145 (`card_span`/`card_run`/`card_piece`), 7249-7294 (`card_merge`), 7314-7371 (`card_merge_relay`), 7446-7526 (`land_card`), 1465-1477 (`relay()` default 2 outside tests); `d1log.rs` whole.
- **CONTRACT**: `docs/contracts/{LD,CP,GX,WT}.md`, LD-A1, LD-A2, LD-A13, LD-A14, LD-A16, CP-A14, CP-A25, GX-A6, GX-A12, WT-A1 read in full. Kit 10.0.26100.9661 is silent on every PC-side barrier below (GX-A6 is the owning silence); nothing here stretches a kit rule.
- **SPEC** (offline mirror `ref/api-docs/`, quoted as the project's anchors rule allows — reference text, nothing executed): `DirectX-Specs/d3d/IndirectDrawing.md` :: 480-510; `DirectX-Specs/d3d/CPUEfficiency.md` :: 930-980; `win32-docs/desktop-src/direct3d12/indirect-drawing-and-gpu-culling-.md` :: 490-545; `DirectX-Specs/d3d/D3D12EnhancedBarriers.md` :: 2052. Exa/native web not used: the barrier rules are in the local spec mirror and in the project's own code idiom.
- **KIT**: graphify-kit reachable (kit graph at `[kit-dir:29a184b6]`); used only to confirm the kit has no statement about PC `ExecuteIndirect` argument-buffer state. The console-side rows (LD-A2, LD-A13) are taken as the contracts write them.
- **MEASURED**: run `rel045-dev2-check/d1-log/bvh-runs/20261202-005948-mangrove-series-s-play/victory.log`, the six `d1 log per frame` lines, re-read in full (not taken on trust from the design).
- **DERIVED**: arithmetic on those lines, shown where used.

---

## 1. P0 findings

### P0-1. T1 destroys the per-piece flag union that today's relay depends on; a piece's second declared span is then never logged and the piece is marked landed

**What v2 says.** §1 T1: "the compact pass … each thread reads one `differs` dword and, if bit 0 is set, appends its slot index to the copy's list"; §2: one `entries`/`slots` record per *compared piece*; T3: "each list entry names the span's `[from, to)`"; and v2 keeps D1-DESIGN-1 §2.4 step 3 ("mark every piece the old fetch would have merged as landed"). §1 T1's "What it also fixes" claims this answers v1's P0-1 "by construction".

**What the code does.**

- A plan's declared ranges are merged only where they touch (`from <= last.1`, host.rs 9595-9601), so two disjoint ranges of one copy in one 64 KiB piece become **two spans, with two distinct `differs` slots** (`at` advances by `span.pieces` per span, host.rs 9640-9652). `CardRange.declared` keeps the *range's* byte span and `CardSpan.from/to` are the range's own offsets (shadow.rs 1289-1322; `card_span` 7126-7131 does not widen `from/to` to the piece).
- On the relay (default) every compare group runs with `mode = 2` (host.rs 9917) and **stores the hash it made** (`CARD_COMPARE` 3238/3315). So the first span's group hashes the whole piece, flags, and stores; the second span's group hashes the same bytes and **finds the hash just stored: clean**. `flagged_pieces`' own doc states the shape exactly (host.rs 4377-4382): "Two ranges of a plan may hold parts of the same 64 KiB piece; the compare hashes the whole piece for each and stores the hash, so the second of them may find it stored already and not flag it."
- Today that is harmless **only because of the union**: `flagged_pieces` reduces to (copy, piece) and the fetch loop then walks *every* range of the plan and fetches the flagged piece clipped to *that range's* span (`binary_search` on (copy, piece), host.rs 10375-10399; `card_piece` = piece ∩ span, shadow.rs 1320-1324). A piece flagged under one range is fetched under all — there is a test named for it (`a_piece_flagged_under_one_range_is_fetched_under_all`, host.rs 4102). The sync path does not need the union because it runs `mode = 1`: both spans compare against the pre-submission hash, both flag, both are fetched.
- Under T1 the union is gone: the compact pass lists **flagged slots**, not flagged pieces. The second span's slot is clean, so it is not in the list, and the first span's entry is clipped (T3) to its **own** declared range. The second range's bytes are neither logged nor fetched. `copy_back_done` still closes both ranges for the flight (relay_land, host.rs 10735-10738) and the design's coverage rule marks the piece landed, so no later compare or fetch revisits it (the hash for the piece is already the current one). **Permanent loss** of the card's bytes in the second range — LD-A1's bytes of the card lost, LD-A2's duty broken.
- The batched form makes it worse: spans of one copy ride one dispatch (12 spans, `CARD_COMPARE` 3151), and two groups of one piece then race on `hashes.Load4/Store4` — the flag outcome is not merely a fixed "first stores, second clean"; it is **nondeterministic per run**. T1's list is therefore not even a stable set: whether the second span is logged depends on intra-dispatch scheduling, which D3D does not promise in any direction (GX-A6 SILENT).

**The design's own measurement already sees the population.** The six log lines: `flagged` 722/522/383/371/449/386 with `flagged pieces were empty` 615/316.7/175.3/159.3/236/182.7 — **43-85 % of flagged slots have zero runs**. The counter's own doc says "should be none" (`d1log.rs`, `FLAGGED_EMPTY`), so this is an unexplained anomaly in the stage-1 output, not a designed-for case. The six lines cannot say whether the empty slot's sibling span was also flagged (safe) or was clean (the loss); the design builds its apply on top of a question its own output leaves open. The near-parity of the card's dwords (247-274 k) with the CPU whole-piece count (253-269 k) suggests most frames resolve the race the safe way, but "most frames" is not a contract.

**Test that must fail.** `d1_a_piece_flagged_under_one_range_is_logged_under_all`: one piece, spans A and B disjoint, relay mode (the hash is stored after A); the card changes a byte in each; the landing must store both bytes. A build that lists only the flagged slot's span fails on B's byte. A second case must force the clean-sibling branch (record A's compare and hash store in an earlier dispatch than B's), because the batched race can pass by luck. Test 3 of v2 (`d1_two_ranges_one_piece_two_entries`) plants **two flagged entries**, a state the relay never produces — it cannot fail on this build.

**Smallest fix.** Keep the piece-level union in the list construction: the CPU knows, per plan per copy, every span that covers each piece (`ranges` + `card_piece`); the compact pass must append **every slot of a piece when any slot of that piece is flagged** (the `slots` table can carry, per slot, the sibling slots, or a per-piece group id; the list may then hold at most the compared-slot count, which it already is sized for). Then T3's per-span clip is correct and the empty slots are genuinely empty. Do not substitute v1's suggested "flagged but empty → whole-piece fetch": today's fetch is already clipped to the span (`card_piece`), so a whole-piece fetch would land bytes the old path does not — a behaviour change, not a fix. A count must also split the empty population: for each empty-flagged slot, was a sibling slot of the same piece flagged? (two counters, free in the same loop in `read_log`). Until that count reads 0 clean-sibling cases, no apply.

### P0-2. T5 removes the live fetch, but the apply's guard number (`fetched_after`) is never re-specified — a title byte sent after the flight's compare can be overwritten

**What v2 says.** §3 CP-A25 row: the apply "cuts every run by `dirty ∪ SentRuns::near(fetched_after)`"; v1 §2.4's `apply_log(..., fetched_after, ...)` is kept. T5 replaces the piece fetch with one copy of the plan's log slice.

**What the code does.** `SentRuns::near(number)` adds what sends **after** `number` took (shadow.rs 1055-1061). v1's `fetched_after` was the relay fetch's queue order (`relay_card_back`: `after` from `QUEUE_ORDER` at the fetch or from the copy-queue branch, host.rs 10561-10578) — correct for a fetch that reads the **live** card side at fetch time, because the fetch sees every send up to `after`. A per-plan log is not live: it holds the card side at **that flight's compare**. The number that describes it is the send order the flight ran behind, `plan.sent_as` (taken with the queue order at record time, host.rs 9484-9498; stored on the plan, 3704-3705).

**Sequence.** Flight N's check list runs; its log holds `C_N` vs `H_N` over the declared span; the plan's `sent_as = n`. The title then writes byte `x` (inside the declared span) with value `v`, and a later submission sends it (`SentRuns` note with number `s > n`; `dirty` is emptied by that send). The landing for flight N applies its log with `fetched_after` = the landing's fetch order `m ≥ s`. `near(m)` filters sends with number `> m` — `s` is not excluded. `x` is not in `dirty` any more. The apply splices the log's `C_N` value over `v`; the title's newer byte is lost (LD-A16 / CP-A25). The window is ordinary: the relay lands 18.7 flights per landing (MEASURED, run 234708), so sends after a flight's compare always exist by the time the landing runs.

**Test that must fail.** `d1_a_title_byte_sent_after_the_flights_compare_survives`: two sends, one plan; the title writes a byte in the plan's declared span after the plan's compare and sends it; the landing must keep the title's byte. A build that passes the landing's fetch order fails; `plan.sent_as` passes.

**Smallest fix.** `apply_log` takes the plan's own `sent_as` (it is already on `CardPlan`), and the text says so in the CP-A25 row and in stage 3's description. The same number is then the one that makes the log's `C` and the guard describe the same moment.

### P0-3. The per-plan args reset is recorded in the sync list, which does not exist when a plan has no CPU-side dirty ranges — the common GPU-only buffer case

**What v2 says.** §1 T1: "The argument words are per plan (§2), zeroed by a 256-byte `CopyBufferRegion` from a zeroed upload region **recorded in the plan's sync list** — a copy command, not a dispatch." §2's diagram shows the reset in the sync list.

**What the code does.** `sync_prelude` is made **only when `dirty` is non-empty** (host.rs 9744-9751: `let sync_prelude = if !dirty.is_empty() { … } else { None }`). A plan is made from declared ranges alone when there is nothing to send (`card_gather` returns `Some` unless declared, dirty and looked are all empty, host.rs 9495-9498). A buffer written only by the shaders (a compute output the CPU does not touch after its first send — the BVH/skinning shape the card buffers exist for) has declared ranges and **empty dirty every frame** after the first send. Its plan therefore has **no sync list**, and v2's only args reset never happens.

- If the per-plan `args` buffer is a fresh committed resource, it is zero-initialised (D3D12's `D3D12_HEAP_FLAG_CREATE_NOT_ZEROED` exists precisely because the default is zeroed), so `args.x = 0`: `ExecuteIndirect` runs **0 groups**, no byte compare, no entries, an empty log — and the apply marks every flagged piece of that plan landed with nothing applied (P0-1's loss for all of them). In the count stage this reads as a **cheap card pass** (0 groups, ~0 ms) on the plans with the most GPU-only traffic: B2 would be measured against a pass that did not run. That is a measurement trap, not just a loss.
- If the buffer is pooled or reused across plans, the plan inherits the previous plan's counts and dispatches the byte compare over the wrong entries — the count is garbage and the apply would write wrong bytes.

The design's test 8 (`d1_zero_flagged_plan_issues_no_compare_dispatch`) **passes** on the broken build: 0 groups is exactly what it asks for. It has no positive control.

**Test that must fail.** `d1_a_plan_with_no_dirty_range_still_resets_its_args`: a plan with two declared spans and **empty** dirty, three flagged pieces; the compact pass must see `args.x = 0` before it runs and the byte compare must dispatch exactly 3 groups. A build that resets only in the sync list fails (0 groups) — and this is the positive control test 8 lacks.

**Smallest fix.** Record the args reset at the head of the **check list**, which exists whenever a log pass is recorded (`check_prelude` is made if any range is compared, host.rs 9752-9759), and make the state transitions explicit (see P1-1). If the args buffer is guaranteed fresh and zero, say that instead and delete the reset claim — but then the buffer cannot be pooled, and the text must say so.

---

## 2. P1 findings

### P1-1. The "UAV barrier" claims are the wrong primitive: the args need `INDIRECT_ARGUMENT`, the log needs `COPY_SOURCE`, and a shader test cannot count either

v2 §1 T1: "a second UAV barrier before `ExecuteIndirect` orders them (D3D12's requirement for a shader-written argument buffer — SPEC … counted by the stage-1 WARP test and by the count line, not assumed)"; §2's diagram: "UAV barrier — the runs are read by the copy engine — CopyBufferRegion".

- The PC rule for a shader-written indirect argument buffer is the resource **state**: the spec says the debug layer errors unless the argument buffer (and the count buffer) is in the indirect-argument state (`IndirectDrawing.md` 506-510), and the sample transitions `UNORDERED_ACCESS → D3D12_RESOURCE_STATE_INDIRECT_ARGUMENT` (`indirect-drawing-and-gpu-culling-.md` 493-496, 540-543). The project's own code already does this: `batch_place` returns `COMMON` for a fresh buffer and `INDIRECT_ARGUMENT` for a reused one, and `batches_common` transitions back (`host.rs` 14026-14037). A UAV barrier alone does not change state and does not satisfy the debug layer; on the legacy model the transition itself is the ordering edge.
- The log fetch copies from a buffer the byte compare wrote as UAV: that needs `UNORDERED_ACCESS → D3D12_RESOURCE_STATE_COPY_SOURCE` (and back for the next plan), not a UAV barrier.
- The `list`/`entries` read by the byte compare as UAVs do need a UAV barrier (v2 has that one right).
- "Counted by the stage-1 WARP test": a shader unit test cannot see a barrier. The indirect harness can run with the debug layer (`indirect.rs` 3820, 4173), so the claim is provable — but only by a test that runs compact → barrier/transition → `ExecuteIndirect` → byte compare with `VICTORY_D3D12_DEBUG=1`. Name it.

**Fix:** state the three edges (args: `COPY_DEST → UNORDERED_ACCESS` → `INDIRECT_ARGUMENT` → `COPY_DEST`; log: `UNORDERED_ACCESS → COPY_SOURCE` → back; list/entries: UAV barrier) and add `d1_fused_pass_states_and_barriers` under the debug layer, failing with the UAV-only version.

### P1-2. T3 clips *inside* the declared range at dword granularity; a declared end that is not dword-aligned drops the card's bytes in the partial dword

`CARD_COMPARE_LOG` sets `a0 = max(lo, (from + 3) & ~3)` and `b0 = min(hi, to & ~3)`, then tests `addr >= a0 && addr + 4 <= b0` (host.rs 3443-3444, 3485). Declared ranges are byte ranges from the title's bindings (`defer_gpu_write`, host.rs 13728-13740; `gpu_writes`, shadow.rs 5026-5054; a root UAV's range is `s.left(a).min(limit)`, draw.rs 2675-2688) and nothing rounds them. A declared range `[0, 6)` with a card store at address 4 writes bytes 4-7; the dword at 4 is not compared (8 > 6), so bytes 4-5 — inside the declaration and written by the card — are neither logged nor stored. Today's fetch is clipped to the span (piece ∩ span) and the merge stores every differing byte in that range, so D1 is **narrower than today** at the ends, not merely narrower than the whole piece. LD-A13 says a raw store writes whole dwords at an address that is not stated to be aligned, so the strict clip is not licensed by the dword rule.

**Fix:** compare dwords that **overlap** the declared range (`a0 = from & ~3`, `b0 = (to + 3) & ~3`) and keep the store to whole changed dwords (the dword rule); or keep the strict clip and prove by a stage-0 count that unaligned declared ends are 0.0 % (print the count). Test: `d1_a_store_at_an_unaligned_declared_end_lands_its_declared_bytes`, declared `[0,6)`, store at 4; bytes 4-5 must land.

### P1-3. v1's P1-4 (fallback policy) is dropped, and a refused log fetch is a silent permanent loss

v2's header says it answers P1-1/P1-3 and carries P0-2/P1-2; it is silent on v1's P1-4. Two of its cases are losses now, because the log replaces the fetch:

- **Fetch refusal** (`fetchmem::skipped`, host.rs 10904-10911; relay 10505-10518): "the pieces stay as they were in title memory until a later fetch of them". Under D1 the hash was already stored at the compare (mode 2), so no later compare flags the piece; the "later fetch" never happens. LD-A2's duty is broken silently. Must mean: today's whole-piece fetch **in the same landing**, or keep the plan's log slot and retry with a counter; the count must be printed.
- **`land_never` / `attr_skipped`**: today those pieces are **skipped**, not fetched (host.rs 10888-10890; relay 10380-10382). The log pass knows nothing of the class policy; an apply that lands their runs changes the policy. The text must say they are left exactly as today (not logged into title memory, range still done with).

Test: `d1_refused_log_fetch_falls_back_to_the_piece_fetch` (a model fetch that refuses once; the piece's bytes must land in the same landing).

### P1-4. v2 answers the `seen` dedupe but not `land::Had`, and the ordering it claims cannot be proven by its test

v1's P0-3 named two dedupes: the relay's `seen` (host.rs 10383-10398) and `land::Had` (`VICTORY_LAND_SKIP=1`, host.rs 10385-10391, off by default). v2's test 4 names only the `seen` one; the log path must bypass both (the `Had` skip is a *fetch* dedupe across landings and would drop a later plan's runs the same way). Also, `relay_card_back` merges through `land::each`/`land::jobs` (host.rs 10601-10636), which runs jobs in parallel; two plans touching the same piece or byte range must not be applied by two jobs (the later plan must write last). v2's test 4 is single-threaded and cannot fail if the build parallelises. **Fix:** state the threading rule (one apply job per copy, plans in flight order inside it, or a proven-disjoint job split) and run test 4 with both plans in one `land::each` batch on two threads.

### P1-5. T4: the 16-bit sub-flag mask has no room in `differs`, and the lane mapping is unproven (false negative = lost byte)

- §1 T4: "writes a 16-bit sub-flag mask **beside the piece's flag**". The `differs` dword is `(folded hash << 1) | flag` (host.rs 3235, 3314) and its bits above 0 are read by `torn::flagged`/`folded` (`host/torn.rs`), `picked_found` (host.rs 3682-3688) and `card_back` (10309). Putting a 16-bit mask there is exactly the v1 P1-3 hazard; T4 needs its own dword/buffer per compared slot.
- "the exact lane mapping is stage 3's own design": if any 4 KiB sub-piece is not fully walked by the sub-hash's lanes, a write in a missed byte leaves every 16-bit hash equal → the sub-piece is never compared → the byte is lost. The design has no test that each sub-piece's *bytes* are covered.
- **Fix/test:** `d1_every_sub_piece_byte_flags_its_sub_piece` — plant one differing byte at the first, a middle and the last byte of each of the 16 sub-pieces (and at the 4 KiB−1/4 KiB boundaries), require the matching sub-flag; run the same bytes through `torn`'s CPU hash to catch a mapping mismatch (that direction is a cost/false-positive, not a loss). T4 stays gated, but the gate must include this test, not only the clustering count.

### P1-6. GX-A6's count still counts the wrong thing (v1 P1-6 unfixed)

v2's GX-A6 row: "counted (one line when the fetch is on the copy queue, `RELAY_COPY=1`, off by default)". That line names a configuration; what the apply leans on is **per-plan application order** (P1-4), which is load-bearing on the default path. The ordinal count (per piece: the plan's flight ordinal against the last applied) must exist and be read **in the apply's stage**, not in stage 4 after it. Say it.

---

## 3. P2 (text/derivation; no loss by themselves)

1. **"Byte for byte" / test 6 overclaim.** The shader emits **dword** runs (`flush` writes `n * 4` bytes from `now`, host.rs 3410-3429), so a one-byte difference becomes a four-byte run and `d1_partial_dword_run_is_byte_exact` tests an input the pipeline cannot produce. The apply can be byte-exact when given sub-dword runs, but the card never gives them. Either add a byte mask (cost) or say plainly it is the existing dword rule with the guard (LD-A13's "value-exact, not store-exact") and retarget/drop test 6.
2. **§2 vs T5 on `entries`.** §2's table calls `entries` a device buffer written by compact/the byte compare; T5 says the CPU reads "the plan's entry records … from mapped PC memory". One must win: they must be mapped like `differs` (host.rs 2988-2996) if the CPU sizes the fetch from them, and the §8 cost table must include the CPU's read (differs 24 kB + the flagged entries' cache lines, ~30-50 kB a frame).
3. **The pool's `MB/16`.** The per-plan slice count is pinned to a measured 16-17 plans a frame, not to the in-flight cap (`late_most` 32 lists, 64 submissions). Plans past the 16th get a zero slice and fall back whole (counted, no loss). Stage 1 must print **plans with no slice**; otherwise B3's no-slot bar will be read as an overflow story when it is a capacity story.
4. **H at the relay/land sites.** v2 says H is not *dirtied* there (correct) but not whether the apply writes the card's bytes into H as `merge_piece` does. "Not at all" is not a loss (the stored hash keeps the next compare clean; a later declared write re-logs a superset, idempotently), but it leaves H stale until the title writes the page, and the design should say which it is. The sync site's `card_changed` range should be the applied runs (the whole differing stretch is harmless there — no later flight — but say it).
5. **Two cursor designs.** §1 T2 puts the cursor at the slice head; §2's `entries` record has a per-entry `cursor`; §5 test 5 resets "the arena". Say which one the byte compare uses; the arena's release is all-at-once at `out == 0` (host.rs 10211-10220), not per plan, so "a plan's slice is held until `card_done`" is true only in the aggregate.

---

## 4. What I could not break

- **WT-A1.** The GPU writes only `entries`/`list`/`args`/`log`; every title byte is stored by the CPU through `land::piece`/`put_changed`; no guard, protection or title-thread wait is added. Holds.
- **v1 P0-1's erase, in the count.** The stage-1 shader's `meta.Store` is per (span, piece) dword (host.rs 3452), and a clean group returns before touching another slot (3459-3461). I could not make one span's dispatch erase another **slot's** meta. The v2 loss is the other direction (P0-1).
- **Plan slot isolation.** `work.taken` advances per plan and is reset only when no plan is out (`card_done` 10211-10220), and `card_results_low` forces a landing before the results area wraps (10178-10184, 11209). I could not alias two live plans' `differs`/log slices.
- **CP-A25's take path.** `card_gather`/`card_record`/`take_now` are untouched; the compare reads the H that was sent.
- **LD-A1 as a value rule**, given the clip and a correct guard number: the apply's splice over a part's positions keeps a title byte beside a changed dword, and `put_changed` stores only changed dwords.
- **The compact pass's read of `differs`.** The existing UAV barrier before the log pass (host.rs 9927-9935) orders the compare's writes; a UAV-to-UAV barrier before the byte compare is the right edge for `entries`/`list`. Could not break the *read* of the flags; the problem is what the flags mean (P0-1).
- **T5's fetch shape** (one range, none at 0): I found no loss in the coalescing itself, only in the barrier (P1-1) and in the refusal path (P1-3).
- **The per-plan arena's isolation from another plan's bytes**: the slice is only reset at `out == 0`; I could not get two live plans onto one slice.

---

## 5. Direct answers to D1-DESIGN-2 §10 (this lens)

- **Q1 (compact reads `differs`, two spans, wrapping).** The barrier is enough to read the compare's flags; the flagged set is **not** the set of spans with differences (P0-1) and, in the batched form, not even deterministic (two groups of one piece race on the stored hash). A plan's `differs` slice does not wrap while the plan is out (`card_results_low`), so no aliasing there; the missing union is the hole.
- **Q2 (entries per plan sufficient?).** Only with (a) the piece-level union (P0-1), (b) the plan's own `sent_as` (P0-2), (c) no `seen`/`Had` dedupe (P1-4), and (d) a per-copy job order (P1-4). As written, entries per plan are not enough: the coverage rule marks the second span landed.
- **Q4 (can the tests be green while false?).** Test 3, yes (it plants both flags). Test 8, yes (0 groups is its expectation; P0-3). Test 4, yes (single-threaded). Test 6, yes (the pipeline never emits 1-byte runs). The missing positive controls are: the clean-sibling branch (P0-1), the no-dirty plan (P0-3), two sends for the guard (P0-2), two threads for the order (P1-4), every sub-piece byte (P1-5).

---

## 6. Not checked

No build, no run, no card test. The empty-flagged split (sibling flagged vs sibling clean) is not measured; the six log lines are re-read but the cause split does not exist yet. H's update at the relay apply is a text question only. No driver behaviour was measured; the barrier/state rules are from the offline spec and the project's own code idiom, not from a run. T4's lane mapping is unproven by design, as the design itself says.