# DESC-TABLE-HOOK-REVISION-1: the builder-hook lever WITHDRAWN as a perf claim; the residual re-scoped

Design reviser, 2026-12-03. Documents only: no code, no cargo, no game, no network write, no
subagent, no worktree edit. This revision answers both independent refutes
(`DESC-TABLE-REFUTE-A-1.md`, `DESC-TABLE-REFUTE-B-1.md`) and supersedes the PERF claims of
`DESC-TABLE-HOOK-DESIGN-1.md`. It keeps the design's diagnosis and correctness assets.

Baseline re-verified read-only: `build-l5-pb14` at `8c2ad1e1de86` (clean). Every `file:line`
below was re-read in THAT worktree. Run evidence re-read from
`rel045-dev2-check\substrate\bvh-runs\20261202-190231-mangrove-series-s-play` (`victory.log`,
`env.txt`). Contracts: `docs/contracts/{CP,GX,WT,MEM}.md` (kit 10.0.26100.9661, own words,
rule ids). Labels: CODE / MEASURED / THEIRS / GUESS; limitation H_Lim / I_Lim / U_Lim.
PB-13 stays the only H_Lim. Nothing here is declared impossible. Withdrawing a perf claim is
correcting an estimate against measurement, not a hardware wall.

Sources, per the holy-grail rule, and why any was skipped:
- graphify-notes: queried (descriptor table builder hook / table_same / fresh_tables / quick /
  SAME_ENTRIES). Surfaced the DESIGN-1 / REFUTE-A / REFUTE-B cluster and the sibling
  SUBMIT-DESCRIPTOR / DESC-SITES notes; no contradicting note. The graph is a snapshot of other
  trees; every line used was re-read in the baseline. Used.
- graphify-code: not re-queried; the refutes already enumerated the candidate sites and this
  revision re-read each in `build-l5-pb14`. Said per source.
- graphify-kit: not walked separately; the console guarantees needed are in our contract set
  (CP-A2/A13/A25, GX-A10/A30/A31, WT-A1/A9/A22, MEM-A16/A29/A30, PB-4/13/18/19), re-read here.
  No kit promise changes a cost or a dependence question. Said per source.
- Exa: not used; every fact is local (baseline code, our measured log, our contracts). No
  driver/D3D12 question remains that the offline spec mirror or the contracts do not answer.
  Said per source.

---

## 0. VERDICT AND WHAT CHANGED

VERDICT: WITHDRAW THE BUILDER-HOOK / CROSS-LIST-CACHE LEVER AS A PERF CLAIM. DO NOT BUILD the
live cache (cost verdict, I_Lim, not impossibility). BUILD A MINIMAL COUNT ONLY (descoped from
the design's five measurements), conditional on the corrected counter spec in section 6, to
size the ONE residual candidate that survives (the within-list memo's own lookup cost,
section 5a) and to settle whether ANY pool-side table work is on the critical path. If that
count shows nothing above the noise floor, CLOSE the descriptor-table perf area with evidence
and refer the remaining descriptor cost to the heap-sync / master-plan step-3 line.

The decisive change is refute B's, and I verified it myself in code and in the printed
counters (section 1): the lever's genuinely new population is at most 2,562 of 53,780 entry
binds a frame (4.8 percent), the make it would cut is already only 0.66 ms a frame and cannot
move across lists at all, and a THIRD memo (`HostHeap.quick`, on by default) already serves
cross-list generation-validated reuse. The design's 12-16 ms prize is wrong by an order of
magnitude and its units flip. The prize is not on the lane as a finding; the lane does not
translate tables. These are corrections of estimate and attribution, not impossibilities.

WITHDRAWN claims (explicit, each marked):
- W1. The "12-16 ms" frame prize (design lines 69, 835) and the "12-16 us/bind" estimator
  inputs (design 209, 524, 762). WITHDRAWN. The measured make is 0.66 ms/frame; the
  contributor's estimator (1000 binds, 80 percent new, 12-16 us/bind) matches neither our
  bind count (53,780), our banked reuse (95.2 percent), nor our per-call cost (~2.9 us pool
  average). One unit, one label: 12-16 US per bind, THEIRS, illustrative, NOT a prize.
- W2. "THE PRIZE IS ON THE LANE" as a MEASURED finding (design 0.3, 8.1). WITHDRAWN as a
  finding. The lane is MEASURED near-saturated; table translation runs on the 8 thin threads,
  not the lane (`queue.rs:588-591`, `behind.rs:498`, `draw.rs:2436`). The table share of the
  lane is U_Lim, unmeasured. Restated: the prize, if any, is the lane's wait on recordings
  attributable to table work, which is unmeasured and bounded by the sensitivity control.
- W3. The stamp's READ SAVING (design 0.2(i): "an unchanged table need not be re-read/re-hashed
  across lists"). WITHDRAWN. Refute A P0-1 is unbreakable: C10 forces the bind-time re-read for
  any unhooked writer, so the read saving is zero on the safe branch; trusting the stamp gives
  a stale hit. The only safe branch re-reads and re-hashes, which buys no read saving.
- W4. Cross-list SLOT REUSE / "skip the re-make" (design 5.1 value, 8.1). WITHDRAWN. Fresh-table
  slots are per-list dynamic, released at `tables_done` (`draw.rs:959-975`); a cross-list hit
  cannot reuse them and must re-make, which is the 0.66 ms that does not move. The mirror slots
  that DO persist are already cached by `quick`. Refute A P1-6, refute B P1-11.
- W5. The SECOND-ORDER GPU-LOCAL premise (design 8.3: removing descriptor reads could reopen
  ring GPU-local placement). WITHDRAWN, and more strongly than refute B P0-4 put it: descriptor
  tables live in the title's SHADER_HEAPS (925.7 MiB span, `descriptor.rs:132,917,1901`), NOT
  in the 27 MiB L0 ring. Removing their reads cannot change the RING's reader census at all.
  The ring-placement question belongs to the ring-route / master-plan step 7, not this lever.
- W6. The `pure_reuse / total binds >= 0.5` GO BAR (design 3.5(i)). WITHDRAWN. It is met by the
  95.2 percent the existing memos already serve (refute A P0-4, refute B P0-1). No cache go bar
  survives, because no cache is proposed.

KEPT (both refutes could not break these; they remain design assets):
- D1-D4 as a DIAGNOSIS: bind translation is not a pure function of table bytes (view generation,
  bind context, list epoch, CBV data at submit). A contents-only key is INVALID. CODE, verified.
- The fail-closed posture (a miss re-reads; an uncovered writer means no serve; a refused build
  means no patch), consistent with CP-A13/CP-A25.
- Exact-byte versus shape-only hooking (`callhook::hook_entry`/`patch_bytes` versus
  `hook_entry_scan`), the all-or-none window rule.
- The S1-S9 stale enumeration (with S6 re-filed, section 7) and the K1-K8 kill classification.
- Ledger co-ownership (UNLEARNED/BOOK-LIVE/SHADOW/LEARNED/REGRESSED), BOOK-LIVE the target,
  LEARNED not proposed.
- Count-first discipline.

---

## 1. REFUTE B'S DECISIVE FINDINGS, VERIFIED MYSELF (CODE + MEASURED)

### 1.1 The THIRD memo exists and is on by default (CONFIRMED)
`HostHeap::mirror` (`descriptor/host.rs:4119`) has a lock-free fast path:
- `:4135` raw `read_unaligned` of `[tag, i, generation]` at the handle;
- `:4137` `key = generation << 32 | index`;
- `:4142-4148` if `tag == VIEW_TAG && quick_mirror() && self.quick[index].load(Acquire) == key
  && view_at(i, generation)` is Some, return the view WITHOUT the slot lock.
`quick_mirror()` (`:5674-5677`) is ON unless `VICTORY_QUICK_MIRROR=0`. The comment at
`:4138-4141` says "most of the asks, from five recording threads". `quick` is per host-heap
slot; the host heap persists across lists, and the key is generation-validated by `view_at`
(`descriptor.rs:1528-1538`, gate `*current == generation` at `:1533`). So `quick` IS already a
cross-list, generation-validated per-slot reuse of the made descriptor. The design never
mentions it. CONFIRMED.

Together with the two memos the design does name:
- `table_same` / `SAME_ENTRIES` (`draw.rs:222-263`): per-thread vector keyed on the 5-tuple
  `(handle, heap ptr, kind, record [u64;4], TESTED_DEPTH)`, epoch-validated, cap 256 (`:244`),
  linear scan `seen.iter().find` (`:232`). `table_entry` (`:4938-4951`) returns on a hit BEFORE
  `mirror`. CONFIRMED.
- `fresh_tables` (`draw.rs:816`, hit `:5107-5121`): per-list HashMap keyed `(table VA, n,
  RecordHash)`, epoch gate `known.epoch == list.epoch()` (`:5113`), cleared at `tables_done`
  (`:970`). CONFIRMED.

### 1.2 The measured ceiling is already printed (CONFIRMED, with range corrections)
From run 190231 `victory.log`, steady shop seconds (re-read, exact quotes):
- `descriptor copies per frame: table fills 0.66 ms in 7053 calls of 54267, others 0.36 ms in
  27492 calls` (the exact line refute B cites). Across the ~54k-bind shop seconds the fills
  read 0.64-0.76 ms; heavier seconds (~60k calls) reach 0.98 ms. So the make ceiling is
  ~0.66 ms/frame typical, ~1.0 ms worst second. MEASURED.
- `table entries not made afresh per frame: 53780, 51218 of them left as they were
  (table_same)` (exact; adjacent seconds 51248/51318/51337 of 53780). That is 95.23-95.46
  percent banked. The genuinely new direct-entry population is at most 53780 - 51218 = 2,562
  (4.8 percent), BEFORE subtracting what `quick` serves after the record read. MEASURED.
- Descriptor heap sync (the `victory_gpu::descriptor` line): steady shop seconds read
  `4.33-4.94 ms (0.58-0.85 ms waited for)`, split `~1.6-1.8 ms asking, ~0.6-0.75 reading and
  comparing, ~1.2-1.6 making`, `heap range asked about 910-937 MiB` (925.7 MiB present).
  Refute B's "4.7-4.9 ms thread, 0.63-0.89 waited" is the upper part of this range; the full
  steady range is 4.3-4.9 thread / 0.58-0.89 waited. MEASURED. This is a SEPARATE counter at a
  separate call site from the table fills; do not add them without checking overlap. Together
  they bound the descriptor area at roughly 5.5 ms thread at most.
- The thin pool: `42337 in 123.9 ms (all threads), 213.6 lists, 339.9 pieces` (~15.5 ms/thread
  over 8). The lane: `that thread worked 39.7 ms` (39.1-39.9 across seconds); card wait
  `stood waiting for the card 10.1-10.6 ms`; card `about 57-59% busy`; frame
  `25.2 fps, 39.7 ms/frame (22.1 preparing: copies 10.0 ms 43.0 MB ...; 10.2 on the GPU;
  4.6 copying back 0.6 MB), 5419 draws`; title `waited 0.0 ms for room ..., 18.8-20.5 ms at
  presents`. MEASURED.

So the design's 12-16 ms figure is wrong by an order of magnitude against the 0.66 ms measured
make, and the whole descriptor area is ~5.5 ms thread, of which the critical-path (waited)
part is ~0.6-0.9 ms. The design's U1 ("the tables share is unmeasured") is true for the LAP
(absent from the arm, `prep_split=0`) but false for the FILLS (printed). CONFIRMED.

### 1.3 The lane does not translate tables (CONFIRMED)
`queue.rs:588-591`: with the lane on, Execute calls `behind::submit(this, lists)` and RETURNS.
`behind.rs:495-499`: the lane's per-submission work is `preparing_put_at(stamp)` then
`entry.what.go(forced)` (`:498`), after `settle(Ask::Lists)` waits each Recording (`:730-733`).
`State::tables` runs at `draw.rs:2436` on the recording/thin threads (`list/thin.rs:322-325`
starts 8; `:376-384` prints ONE all-thread sum, no per-thread max). So the lane's ~39.7 ms is
~29 ms own serial `go` + ~10.3 ms card wait; the table translation is on the pool, not the
lane. Cutting 0.66 ms of fills spread over 8 threads removes ~0.08 ms from any one thread.
The table share of the lane is U_Lim. CONFIRMED.

### 1.4 M5 is blind twice (CONFIRMED, with one correction to B)
`readcensus::record` production call sites: `host.rs:15992`, `host.rs:16114`, AND
`texture.rs:1590` (refute B named only the two host sites; the texture site is also live, but
it does not change the finding). The descriptor table reads are raw `read_unaligned` and call
NO `record`: `draw.rs:4940` (`[u64;4]`), `draw.rs:5097` (`[u32;3]` hash loop),
`descriptor.rs:1547` (`record_at`), `:1557` (`view`), `:1567` (`words`). Grep confirms no
`readcensus` in `draw.rs` or `descriptor.rs`. And the tables live in `SHADER_HEAPS`
(`descriptor.rs:132`, registration `:917`, `:1901`), the 925.7 MiB span, NOT the 27 MiB ring.
So a ring-filtered census excludes descriptor reads by construction, and even an unfiltered
census never sees them. M5 as written reports zero descriptor reads on every build. CONFIRMED.
Consequence for W5: the second-order GPU-local premise is mis-filed at the memory level, not
just the instrument level.

### 1.5 Coz absent; bar (ii) unanswerable in stage 1 (CONFIRMED)
Grep for `coz`/`VICTORY_COZ` over `build-l5-pb14/crates`: NO matches. Coz is not in this
baseline. SETTLE-COMPARE-COZ-1 records "the submitting thread is not a pause point", so even
after a merge the lane's table-adjacent wait is outside Coz's pause set. Bar (ii) ("lane wait
moves" or a causal delta) is a property of the BUILT cache, not of the count. CONFIRMED. The
fix is the per-bind inflation sensitivity control (section 6.3), not Coz.

### 1.6 190231 is a diagnostics count exe, not the baseline (CONFIRMED)
`victory.log:9`: `emulator 0f59631f1 (max/count-launch)`. `env.txt`: `VICTORY_PACE_COUNT=1`,
`VICTORY_L0_RING_COUNT=1`, `VICTORY_GPU_RO_LEAVES=1`, `VICTORY_TABLE_SAME=1`, `VICTORY_THIN=1`,
`VICTORY_THIN_THREADS=8`, `VICTORY_UNIFIED_BACK=0`; the live switch line shows `prep_split=0`
and `present_drain` flipping 0 -> 2 across phases (throttle phases). Draws 5419-5537 across
seconds, NOT matched. The design's baseline is `8c2ad1e`, a different tree. Per
HOW-WE-MEASURE ("Diagnostics counters can slow the exe; their frame times are not used for
perf verdicts"), 190231 is a DIAGNOSTICS arm: quote only RATIOS and structural facts from it,
not frame-ms verdicts. Note also `unified_back=0` (copy-back on), which is NOT the shipped
default (`unified_back=1`); its 4.6 ms copy-back term reflects that. CONFIRMED.

### 1.7 The cheaper lever B flags is real (CONFIRMED mechanism, ceiling unmeasured)
`same_known` (`draw.rs:226-234`) is a linear scan over a per-thread vector capped at 256
(`:244`), run on 53,780 entry binds a frame. With 213.6 lists/frame (thin line), that is
~252 direct entries per list, so the vector runs near its cap and the average scan is ~128
entries. Total comparisons ~7M/frame (arithmetic on MEASURED binds/lists/hit-rate), ~0.9M per
thread. At ~1-2 ns/comparison (GUESS, cache-resident 48-byte tuples, early-exit on the handle
field) that is ~0.9-1.8 ms/thread, ~7-14 ms all-thread: plausibly LARGER than the 0.66 ms make.
The ms is U_Lim until measured; the comparison COUNT is measured-derived. `same_note` silently
drops entries past 256 (`:244-246`), so the 95.2 percent hit rate is on a truncated vector
(refute B P2-3). This is the within-list memo's OWN lookup overhead, a different cost from the
cross-list re-translation the design targeted, and it is the one residual candidate worth
sizing (section 5a). CONFIRMED mechanism.

---

## 2. REFUTE A'S FOUR P0s, VERIFIED MYSELF (CODE)

- P0-1 (re-read vs trust): CONFIRMED. `mirror` re-reads the record UNDER the slot lock
  (`descriptor/host.rs:4153-4163`) precisely because the title may have written over it (the
  CC1-CC4e comment). C10 ("an unhooked writer MUST force a re-read") can only be implemented by
  re-reading; the stamp cannot see a writer it does not hook. `xmem.rs:183-193` sets
  `MEM_WRITE_WATCH` only on an auto-addressed (`base.is_null()`) non-placeholder reservation,
  so whether the ring/heap is watched is not established. The safe branch re-reads; the read
  saving is zero (W3).
- P0-2 (our own descriptor writes): CONFIRMED. `record()` (`descriptor.rs:1488-1497`) writes
  `[VIEW_TAG, i, generation]` via `write_unaligned` (`:1494`), called at `:1579, 1581, 1602,
  1614, 1711, 1722, 1745, 1752` (Create*View / CopyDescriptors HLE). These are OUR writes into
  table ranges, invisible to a guest-writer hook and absent from the design's coverage census.
- P0-3 (CBV on a cross-list hit): CONFIRMED. `list.defer_constants(to, address, size, slot,
  &buffer, gpu)` at `draw.rs:5271` records a per-list deferred copy. The `fresh_tables` hit
  path (`:5107-5121`) returns the made offsets WITHOUT re-running the CBV branch. Dynamic slots
  are per-list (`:817-820`), released at `tables_done` (`:959-975`, `release_dynamic` +
  `fresh_tables.clear()`). A cross-list hit that skips the making loop records no copy for the
  new list and cannot reuse the released slot.
- P0-4 (pure_reuse epoch): CONFIRMED. `HostList::epoch` is "no two lists have the same"
  (`host.rs:2135-2138`), from a global counter `next_epoch()` (`:14351-14354`), bumped on
  `changed_something` (`:12985-12987`). So `pure_reuse` keyed on `list.epoch()` can only count
  WITHIN-list re-binds, exactly the population `fresh_tables`/`table_same` already serve. The
  go bar would be met by the wrong population.

A's P1s also verified: P1-1 reader key (`draw.rs:5106`) omits selected/root-constants/kind, the
memo fast path is gated `once = ready_once() && selected.is_empty() && !group.has_uav`
(`:5111`); P1-2 `ringbook::chunk_taken`/`chunk_given_back` return when `!on()`
(`ringbook.rs:298-301, 350-353`), `VICTORY_RING_BOOK` default "" (`ringhook.rs:59-62`); P2-2
`KIND_SHIFT=30`, `GENERATIONS=(1<<30)-1` (`descriptor.rs:1126-1128`); P2-4 the memo fast path
does NOT call `view_at`, and `forget` (`:1500-1524`) bumps the view generation but not the list
epoch. All CONFIRMED.

---

## 3. P0/P1 CLOSURE TABLE (BOTH refutes; named failing tests)

Closure kinds: WITHDRAWN (the hazard is moot because the cache is not built; the named test is
preserved as a design asset, NOT BUILT), CORRECTED (the counter/control spec is fixed and the
named test binds the count stage), CARRIED (applies to the residual lookup lever, section 5a).
Every named test is a conformance test for its rule with a case that MUST fail; a zero without
its positive control proves nothing. Tests run through `python -I tools/check.py`; quote its
WORKBOARD line, never hand-write "passed".

### Refute A

| Finding | Closure | Named failing test (and positive control) |
|---|---|---|
| P0-1 re-read vs trust | WITHDRAWN (W3). The safe branch re-reads; no read saving claimed. | `stamp_hit_without_reread_is_refused` (must-fail: a hit that skips the span re-read serves a stale record after an unhooked write); positive: the re-reading hit catches the write. NOT BUILT (cache withdrawn). If revived, C10 + this test bind it. |
| P0-2 own record() writes | WITHDRAWN (no guest hook built). Asset kept: any future stamp MUST count layer writes. | `layer_descriptor_write_forces_reread` (must-fail: a `record()` into a cached range that does not bump the stamp serves stale); positive: bumping the stamp on `record()` forces the miss. NOT BUILT. |
| P0-3 CBV cross-list hit | WITHDRAWN (W4, no cross-list slot reuse). | `two_lists_same_cbv_table_second_data_copied` (must-fail: list B's hit skips `defer_constants`, B's draw reads recycled/A's data); positive: re-running the CBV branch on every hit copies B's data. NOT BUILT. |
| P0-4 pure_reuse epoch | CORRECTED + WITHDRAWN bar (W6). The reuse split is reported for the RECORD, not as a cache go bar. | `cross_list_reuse_not_counted_as_same_list` (must-fail: a counter keyed on `list.epoch()` reports two lists binding the same unchanged table as `pure_reuse=0` cross-list); positive: the M2-generation-keyed split reports `reuse_cross_list>=1` for two lists, same reader, unchanged table, and MUST NOT when a view generation moved. Binds the corrected count (section 6.4). |
| P1-1 key omits selected/kind | WITHDRAWN (no cache key built). Asset kept. | `computed_index_bind_not_served_a_direct_bind_translation` (must-fail: a key on the reader tuple alone serves a `selected={}` translation to a non-empty-selected bind, skipping `readable`); positive: adding `(selected, kind, has_uav)` to the key forces the miss. NOT BUILT. |
| P1-2 S6 ringbook off / third site | WITHDRAWN + RE-FILED (S6 is heap reuse, not ring; section 7). | `cache_refuses_ring_table_when_book_off` (must-fail: with `VICTORY_RING_BOOK` off the cache serves a ring table whose chunk was reused); positive: book required on, or refuse. NOT BUILT. Re-filed test `heap_reuse_invalidates_entry` carried to section 7. |
| P1-3 S3 alias no detector | WITHDRAWN. Asset kept: a stamp must resolve store VA to canonical backing. | `alias_write_through_scatter_forces_reread` (must-fail: a write through a second VA of the same page does not invalidate the first VA's entry); positive: canonical-identity keying invalidates. NOT BUILT. |
| P1-4 check-then-protect not mechanised | WITHDRAWN. Asset kept: name the lock (section 7 C11). | `write_between_stamp_and_serve_is_caught` (must-fail: a write injected on another thread between stamp validation and serve is missed); positive: validation+serve under one slot lock catches it. NOT BUILT. |
| P1-5 one leaked cell, multi-writer | WITHDRAWN. Asset kept: per-range monotonic generation, lock-free identity. | `two_builders_one_range_lose_no_generation` (must-fail: builder Y's generation 8 overwritten by X's completion 7, a bind serves a translation missing Y's write); positive: per-range monotonic counters lose none. NOT BUILT. |
| P1-6 slot indices invalid cross-list | WITHDRAWN (W4). | `cross_list_hit_reuses_released_slot` (must-fail: a hit returns a dynamic slot released at `tables_done`); positive: the cache value excludes slot indices, re-makes into the current list. NOT BUILT. |
| P1-7 dep_cbv is a read | CORRECTED (section 6.5): dep_cbv dropped from the go path; if kept, hash during the existing copy, label the data part U_Lim. | `dep_cbv_hashes_without_second_read` (must-fail: counting "data changed since last bind" with no retained previous hash reports 0 always); positive: an incremental hash during the copy + a per-address last-hash map raises it on a real change. Binds only if dep_cbv is kept for the record. |
| P2-1 citations | CORRECTED (section 9). | n/a (wording). |
| P2-2 generation wrap | KEPT as U_Lim (2^30 generations at one index, unreachable in a session). | n/a; labelled, no fix now. |
| P2-3 REGRESSED journals after the fact | CORRECTED: a stale serve must be a fail-closed REFUSAL, the journal is an audit not a control. Asset kept. | `stale_serve_refused_not_journaled` (must-fail: the cache serves then journals; the title already displayed wrong material); positive: refuse before serve. NOT BUILT. |
| P2-4 memo understates D1 | CORRECTED: the existing memo is content+reader+epoch, NOT content+generation; it does not call `view_at` on the hit path. This is console-faithful (the console copies descriptors at bind, so a mid-list destroy does not change already-bound bytes), a SILENT-area observation, NOT a new hazard and NOT a perf lever. | n/a (diagnosis correction). No counter built for it. |

### Refute B

| Finding | Closure | Named failing test (and positive control) |
|---|---|---|
| P0-1 double count (G-1/G-6) | CORRECTED + WITHDRAWN bar (W6). Reuse split reported for the record; no cache go bar. | `banked_reuse_not_barred_as_new` (must-fail: a go bar on `pure_reuse/total>=0.5` passes on the 95.2 percent `table_same` already serves); positive: the bar, if any, attaches only to `reuse_cross_list` AND to the lookup-cost lever, never to banked reuse. Binds the corrected count. |
| P0-2 0.66 ms ceiling never quoted | CORRECTED (sections 0, 1.2, 5). "Material" defined numerically (section 6.6). | `material_bar_not_declared_on_unnumbered_lap` (must-fail: a bar saying "material share of the pool" with no number is declared met on a 1.6 percent lap); positive: the numeric bar (lookup >= threshold AND sensitivity delta >= noise floor) can fail. Binds the count. |
| P0-3 lane attribution | CORRECTED (W2). Lane own-go CPU + recording wait made gating numbers (section 6.2). | `lane_table_share_not_assumed` (must-fail: a claim "the prize is on the lane" with no per-thread max / recording-wait split); positive: the split shows whether one thread's tail gates a Recording the lane waits on. Binds the count. |
| P0-4 M5 blind + wrong memory | CORRECTED + WITHDRAWN second-order (W5). M5 dropped from the go path; if run for the record, instrument the raw sites and cover SHADER_HEAPS, not the ring. | `census_live_marks_shader_heap_not_ring` (must-fail: the design's `census_live` marks a ring page and reads zero descriptor reads); positive: after instrumenting `draw.rs:4940,5097` / `descriptor.rs:1547,1557,1567`, a known table bind marks a SHADER_HEAPS page. This test MUST fail as the design wrote it, which is the finding. |
| P0-5 bar (ii) unanswerable in stage 1 | CORRECTED: bar (ii) replaced by the per-bind inflation sensitivity control (section 6.3); Coz dropped. | `sensitivity_control_moves_frame_or_refutes` (must-fail: a null frame delta when table work is inflated by a known 10-35 ms all-thread is read as "material"); positive: a frame delta proportional to the inflation establishes the critical-path slope, a null delta refutes the lever (I_Lim, off critical path). Binds the count. |
| P1-1 M1 source not in arm | CORRECTED: one dedicated atomic timer around `State::tables` under `VICTORY_DESC_TABLE_COUNT`, NOT `PREP_SPLIT=2`; clock cost named. | `tables_lap_live_under_count_switch` (must-fail: with `prep_split=0` the tables lap reads 0 and is declared "no table cost"); positive: a synthetic inflation of the tables body raises the dedicated lap, and the parts sum to the draw total. Binds the count. |
| P1-2 per-thread max absent | CORRECTED: per-thread `[AtomicU64;32]` of table ms, printed max/mean/argmax. | `per_thread_max_printed` (must-fail: one all-thread sum is read as "no thread gates"); positive: a synthetic stall on one thread raises its max and the argmax. Binds the count. |
| P1-3 coverage M6 | WITHDRAWN (no stamp built, so no coverage bar). Asset kept: if a hook is ever revived, M6 `stampable share of cross-list reuse >= 0.8` binds it. | `coverage_bar_not_skipped` (must-fail: a cache serves ranges whose writers are not all byte-verified); positive: M6 gates serve. NOT BUILT. |
| P1-4 dep_context is a miss | CORRECTED: any invalidation bar counts only entry-destroying events (S1 content-gen move, C10 unhooked write, S3 alias, S6 heap reuse, S7 landing); `dep_context` reported separately as misses. | `context_miss_not_counted_as_invalidation` (must-fail: summing dep_context into the invalidation bar fails it on a many-reader scene that costs nothing); positive: the bar counts only destroyed/re-keyed entries. Binds only if an invalidation bar is kept (it is not, cache withdrawn). |
| P1-5 dep_cbv no previous hash | CORRECTED (with A P1-7): dropped from go path; if kept, incremental hash during the copy + last-hash map, cost named. | `dep_cbv_hashes_without_second_read` (as A P1-7). |
| P1-6 S4 completion edge | WITHDRAWN + CORRECTED enumeration (section 7): no single builder, so no completion edge; the non-fresh path hashes ONE record (`draw.rs:4940`), not the span, so a partial table there is not caught by the hash. Asset kept: refuse to serve ranges built by more than one covered writer. | `partial_table_non_fresh_path_not_hash_caught` (must-fail: a mid-build table on the non-fresh path is served because the single-record hash matches); positive: refuse multi-writer ranges. NOT BUILT. |
| P1-7 C11 no named lock | CORRECTED (section 7 C11): the existing slot lock is inside `mirror`, which a cached path skips; name `self.made.lock(index)` (or the heap slot-stripe lock) for every served bind, or restrict to the fresh-table path where the whole-span hash is the check. | `write_between_stamp_and_serve_is_caught` (as A P1-4). NOT BUILT (cache withdrawn); the named lock is the asset. |
| P1-8 Coz absent / lane not pause point | CORRECTED: Coz dropped from the go path; sensitivity + per-thread timers decide. | n/a (instrument removed). |
| P1-9 units flip | CORRECTED (W1, section 9): one unit (us/bind), one label (THEIRS illustrative), everywhere. | n/a (wording). |
| P1-10 190231 provenance | CORRECTED (section 9): labelled diagnostics arm, unmatched draws, unified_back=0; ratios only; prize restated against matched draws at the shop on the current baseline. | n/a (provenance). |
| P1-11 slots cannot carry cross-list | WITHDRAWN (W4, with A P1-6). | `cross_list_hit_reuses_released_slot` (as A P1-6). NOT BUILT. |
| P1-12 SAME_ENTRIES cheaper lever | CARRIED to section 5a: the residual candidate. M1' splits `tables_same_lookup` vs `tables_make` vs `tables_fresh_hash`. | `lookup_split_isolates_scan_cost` (must-fail: the tables lap is reported as one number so the scan cost is invisible); positive: the split shows the scan share, and a hash-set A/B at matched draws resolves it. Binds the count and the candidate lever. |
| P2-1 citations | CORRECTED (section 9). | n/a. |
| P2-2 count vs merged-exe contradiction | CORRECTED (section 8): ONE count exe, ONE shop launch (count + sensitivity phases), then a SEPARATE candidate-lever exe and its own A/B if the count opens it. | n/a (plan wording). |
| P2-3 cache cap/eviction; SAME_ENTRIES drop | CORRECTED: the count prints `same_note` drops past 256; no cache cap needed (cache withdrawn). | `same_note_drops_printed` (must-fail: the 95.2 percent hit rate is quoted without the drop count, on a truncated vector); positive: the drop count is printed beside it. Binds the count. |
| P2-4 room vs presents | CORRECTED (section 9): quote BOTH wherever the 0.0 room wait is used. | n/a (wording). |
| P2-5 S6 mis-filed | CORRECTED (section 7): S6 re-filed as heap reuse/remap (PB-4), not ring reuse, unless a table range is shown to sit in the ring. | `heap_reuse_invalidates_entry` (must-fail: a heap slot remap/reuse leaves a stale entry served); positive: PB-4 generation keying invalidates. Asset, NOT BUILT. |
| P2-6 L5 mutants module absent | CORRECTED: the four mutants live in a module that does not exist; "machine-checkable" is a PLAN, not a property. Nothing labelled L5. | n/a (honesty label). |

---

## 4. WHAT THE WITHDRAWAL DOES NOT DECLARE

No impossibility. The cross-list cache is DO NOT BUILD on COST and COVERAGE (I_Lim): the
genuinely new population is <= 4.8 percent, the make is immovable across lists, the residual
read/hash/resolve is bounded ~0.5-0.8 ms all-thread (U_Lim arithmetic on measured counts),
under 0.1 ms/thread, below any noise floor; the stamp coverage census is not clean (A P0-1/2/3,
B P1-3); and the lane attribution is unmeasured (B P0-3). A different implementation could
build it; it would not pay today. PB-13 remains the only H_Lim (GPU DMA bypasses the CPU dirty
bit), handled by refusal, and it is not the reason for the withdrawal. The withdrawal corrects
an estimate against measurement; it does not wall the lever.

---

## 5. THE RE-SCOPED RESIDUAL (honest candidates, measured ceilings, critical path)

### 5a. The within-list memo's OWN lookup cost (SAME_ENTRIES scan): the surviving candidate
- What: replace the `same_known` linear scan (`draw.rs:226-234`, up to 256 5-tuple comparisons
  per entry bind) with a hash set, one commit, default off, byte-identical old path. No builder
  hook, no stamp, no coverage census, no cross-list correctness surface. It is the same
  HashMap-with-AddressHash pattern `fresh_tables` already uses (`draw.rs:816`).
- Population: 53,780 direct entry binds/frame (MEASURED), 95.2 percent hits. ~252 entries/list
  (213.6 lists/frame, MEASURED), so the vector runs near its 256 cap; ~7M comparisons/frame
  (arithmetic on measured counts). `same_note` drops past 256 (count the drops).
- Measured ceiling: UNMEASURED (U_Lim). The scan cost sits inside the tables lap, which is
  absent from the 190231 arm (`prep_split=0`). GUESS ~0.9-1.8 ms/thread (~7-14 ms all-thread)
  at ~1-2 ns/comparison; plausibly larger than the 0.66 ms make. The M1' split (section 6.1)
  measures it directly. This is NOT a claim it wins; it is the one residual with a plausible
  material ceiling.
- Critical path: UNKNOWN (U_Lim). It is pool work on the 8 thin threads, not the lane. Whether
  one thread's lookup tail gates a Recording the lane waits on is exactly what the per-thread
  max (section 6.1) + lane recording-wait split (section 6.2) + sensitivity control (section
  6.3) decide. If the sensitivity is null, this lever is 0 frame-ms too (I_Lim, off critical
  path), and the area closes.
- Contract: WT-A1 (no lock/wait added on a title store; this is OUR pool path, not a guest
  hook, so WT-A1 is not even engaged), GX-A30 (no cross-list bound-state carry; the hash set is
  per-thread per-epoch exactly as the vector is, cleared on epoch change). The change preserves
  `same_known`/`same_note` semantics (find-by-key, epoch clear, cap-256 drop) or counts the
  difference. SILENT-area behaviour is unchanged (it is a lookup data structure, not a
  freshness change).
- Tests (CARRIED, bind the candidate lever if the count opens it):
  `hashset_same_known_matches_vector` (must-fail: the hash set returns a different hit/miss than
  the vector for the same key sequence); positive: identical decisions over a fixture incl.
  epoch clear and cap drop. `hashset_off_path_byte_identical` (must-fail: the off path changes
  what is made); positive: off = the vector path, byte-identical. `lookup_ab_resolves_at_matched_draws`
  (the shop A/B, matched draws, noise floor section 6.6).

### 5b. The descriptor heap sync (4.3-4.9 ms thread / 0.58-0.89 waited): REFER, do not re-open
- This is the heap mirror round's ask/read/make (the `victory_gpu::descriptor` line), a
  DIFFERENT cost from the table fills and from the SAME_ENTRIES scan. Its critical-path share
  is the WAITED part (~0.6-0.9 ms), below the 1.2 ms launch noise floor but near the 0.4-0.8 ms
  same-launch flip resolution. The asking ~1.6-1.8 ms over the ~925 MiB heap span is the
  write-watch query cost, the master-plan step-3 shape (ask once per flush / QUIET marking).
- It is already adjudicated: DESC-SITES-REFUTE-B = DO NOT BUILD hooks on today's numbers
  (ceiling 2.4 ms < 3 ms go rule; board 19:13, 23:18). I do not re-open it as a new lever. Refer
  it to the DESC-SITES line and master-plan step 3. The ~0.6-0.9 ms waited is the only
  critical-path part, and it is below the noise floor for a launch-to-launch verdict.
- Population/ceiling: MEASURED (section 1.2). Critical path: the waited part is on the
  submitting thread; the ask/read/make thread time is aside. U_Lim on whether reducing the ask
  moves the waited part (it is the same sensitivity question).

### 5c. Nothing above the noise floor: the honest fallback
- The cross-list re-translation residual (the design's actual target) is <= 2,562 binds/frame,
  bounded ~0.5-0.8 ms all-thread, under 0.1 ms/thread (B P0-1 arithmetic, U_Lim). That IS below
  every noise floor. If the M1' split shows the SAME_ENTRIES lookup is also small, OR the
  sensitivity control shows pool table work is off the critical path, then the honest verdict
  for the whole descriptor-table perf area is "nothing above the noise floor", and it closes
  with evidence. The remaining descriptor cost (heap sync waited ~0.6-0.9 ms) is referred to
  5b. This is a legitimate outcome, not a failure of the count.

---

## 6. THE CORRECTED COUNTER SPEC (minimal count, descoped; the only stage that may build)

Switch `VICTORY_DESC_TABLE_COUNT` (launch var, default ""/0 = off). Off: no counters, no
timers, no probes; the bind path byte-identical to the baseline (one relaxed load of the switch
per frame). On: count only; the bind path still translates exactly as today. NO builder hook,
NO cache, NO dependence probes that change what is made. The sensitivity probe (6.3) is a
separate diagnostic switch, default off, paired in both arms.

The design's M2 (generation ratio), M3 (post-construction modification), M4 (dependence
counter) are DROPPED from the go path: the lever they decide is withdrawn. They are kept below
only as corrected definitions for the RECORD if MAX wants them, not as go bars.

### 6.1 M1': the tables lap, split, with its own timer and per-thread max
- One dedicated atomic pair (start/end) around `State::tables` (`draw.rs:2436`) under
  `VICTORY_DESC_TABLE_COUNT`, NOT `PREP_SPLIT=2` (which adds ~39k clock reads/frame on the
  recording threads and is absent from the arm; refute B P1-1). Name the clock-read cost in the
  same line.
- Split the lap into: `tables_same_lookup` (the `same_known` scan + `table_entry` mirror ask),
  `tables_fresh_hash` (the RecordHash loop `draw.rs:5092-5104`), `tables_make` (the dynamic
  alloc + driver copies, the 0.66 ms term). The split isolates the residual candidate (5a).
- Per-thread `[AtomicU64;32]` of table ms (and of whole-list translation), printed
  max/mean/argmax (refute B P1-2). The max decides whether one thread's tail gates a Recording.
- Print `same_note` drops past the 256 cap beside the hit rate (refute B P2-3).
- Positive control `tables_lap_live_under_count_switch`: a synthetic inflation of the tables
  body MUST raise the lap; the parts MUST sum to the draw total. A lap reading 0 with
  `prep_split=0` is UNKNOWN, never "no table cost".

### 6.2 The lane split (gating, not optional)
- The lane thread's wall ms split into: own `go` CPU (`behind.rs:498`), wait on recordings
  (`settle`/`Recording::wait`, `:730-733`), and card wait (the printed `stood waiting for the
  card`). Per frame.
- The title's waits: room AND presents, both quoted (refute B P2-4).
- Positive control `lane_recording_wait_live`: a synthetic stall in one Recording MUST raise
  the lane's wait on recordings. This is the number that decides whether pool table work is on
  the critical path (refute B P0-3).

### 6.3 The sensitivity control (replaces bar (ii); Coz dropped)
- A diagnostic inflation switch (default off, paired in both arms), adding a fixed delay on a
  named table path, two phases each:
  - per fresh-table hash/make call (~7,053/frame): +2 us and +5 us => ~14 and ~35 ms all-thread
    added;
  - per direct-entry `same_known` call (~53,780/frame): +0.2 us and +0.5 us => ~11 and ~27 ms
    all-thread added (this probes the LOOKUP path specifically, the 5a candidate).
- Read the frame/lane delta per added ms. If the frame does not grow when table work grows by
  10-35 ms all-thread, the lever is OFF the critical path (I_Lim) and no pool-side table cache
  or hash set can help. If it grows proportionally, the count has a measured sensitivity slope
  and the actual saving = (measured lookup ms) x (slope), which must clear the noise floor
  (6.6) to justify a commit.
- The inflation changes timing only, never what is made; off-path byte-identical. Positive
  control `sensitivity_control_moves_frame_or_refutes` (section 3, B P0-5).
- State which noise floor applies (6.6). Coz is absent and the lane is not a pause point
  (refute B P1-8); it is NOT an instrument here.

### 6.4 The reuse split (for the RECORD, not a go bar)
- Report `reuse_same_list` (banked by `fresh_tables`/`table_same`), `reuse_cross_list` (the
  genuinely new population, keyed on the M2 generation = (table VA, content hash, resolved
  view-generation tuple) + reader + CBV data, IGNORING the raw list epoch), and `reuse_quick`
  (banked by `quick`; a new quick-hit counter if MAX wants it). The existing line already gives
  `reuse_same_list` = 51,218 of 53,780; `reuse_cross_list` <= 2,562 before quick.
- `dep_epoch` is expected to fire on EVERY cross-list bind (epoch unique per list); report it
  as a diagnostic, never as a prize reduction (refute A P0-4).
- Positive control `cross_list_reuse_not_counted_as_same_list` (section 3, A P0-4): two lists
  binding the same unchanged table, same reader, MUST raise `reuse_cross_list>=1`; a moved view
  generation MUST NOT.
- NO go bar attaches to this split. The cache is withdrawn. It documents that the redundancy is
  already banked.

### 6.5 M2/M3/M4 corrected definitions (RECORD only, dropped from the go path)
- M2 generation: key on (table VA, content hash, resolved view-generation tuple), NOT the list
  epoch; note that VA-in-key counts the same content in two heaps as two generations (refute B
  per-counter table).
- M3: redefine as "content-hash changes observed BETWEEN successive binds of the same table
  VA" (a bind-to-bind delta). It CANNOT see mid-build writes without a builder entry;
  "construction ends" is undefined for a set of writers (refute B P1-6). Label mid-build
  UNKNOWN (U_Lim). Do not call it "post-construction modification".
- M4: `dep_context` is a MISS (re-translate for that reader), not an invalidation; report it
  separately, never sum it into an invalidation bar (refute B P1-4). `dep_cbv` has no previous
  hash today; if kept, hash incrementally during the existing copy + a per-address last-hash
  map, and name the cost (refute A P1-7, B P1-5); otherwise label the data part U_Lim.
  `dep_viewgen` must read `views.list[i].current`, not just `view_at` returning None (which
  also means never-valid). These are diagnostics for the record; the lever they decided is
  withdrawn.

### 6.6 "Material" defined numerically; the noise floors
- The measured make ceiling is 0.66 ms/frame (immovable cross-list). The lookup ceiling is
  unmeasured (5a).
- Noise floors (refute B P0-5, PERF-LAUNCH-1): same-launch live flips resolve 0.4-0.8 ms;
  launch-to-launch is ~3 ms. A 1.2 ms bar is valid ONLY inside one launch.
- A pool-side table lever (5a) is "material" ONLY IF BOTH:
  (i) `tables_same_lookup` >= 1.0 ms all-thread in the count arm (a numeric threshold: it must
      be at least comparable to the whole 0.66 ms make to be worth a commit), AND
  (ii) the sensitivity control (6.3) shows a frame delta >= 0.8 ms (the same-launch resolution)
      for the inflation dose, i.e. a non-null critical-path slope, AND the projected saving
      (lookup ms x slope) >= 0.8 ms.
- Below either, DO NOT BUILD the hash set; the count is then for the record and the area closes
  (5c). No bar attaches to banked reuse (W6). No bar attaches to the cross-list cache
  (withdrawn).

### 6.7 M5 (census): dropped from the go path; corrected if run for the record
- The second-order GPU-local question is WITHDRAWN (W5): descriptor tables are in SHADER_HEAPS,
  not the ring, so their reads were never a ring-placement precondition. M5 does not decide
  anything for this lever.
- If MAX runs the census for the record: instrument the raw read sites (`draw.rs:4940,5097`,
  `descriptor.rs:1547,1557,1567`) with `readcensus::record` under the census switch, and report
  TWO separate censuses: shader-heap reads (the descriptor question) and ring reads (the
  placement question, which belongs to the ring-route). `census_live` MUST mark a shader-heap
  page, not a ring page (refute B P0-4). The design's ring-filtered `census_live` MUST fail as
  written; that is the finding.

---

## 7. THE CONTROLS B FLAGGED, FIXED (C3, C5, C8, C9, C11; S6 re-filed)

These are corrected as DESIGN ASSETS. The cache is withdrawn, so none is built in stage 1;
they bind any future revival and are recorded so the enumeration stays honest.

- C3 (was "ring reuse"): RE-FILED. Tables live in SHADER_HEAPS, not ring chunks (section 1.4).
  The hazard is HEAP slot reuse/remap (PB-4 generation moves on destroy/recreate, unmap/remap,
  page replacement), not ring give-back/take. Corrected control `heap_reuse_invalidates_entry`
  (must-fail: a heap remap/reuse leaves a stale entry served; positive: PB-4 generation keying
  invalidates). The ring-reuse control (`stale_survives_ring_reuse`) is kept ONLY for a table
  range actually shown to sit in the ring, and requires the ringbook on (`ringbook.rs:298,350`
  return when `!on()`; `VICTORY_RING_BOOK` default "" `ringhook.rs:59`), with the third release
  site (OP-9) in the coverage census. A fail-closed test for an UNOBSERVED reuse site is added
  (the book-off case must refuse to serve).
- C5 (byte-check refusal): VACUOUS in stage 1. There is no builder entry to byte-check (the
  builder is not uniquely identified, design 4.2; HEAP_HOOKS 340 absent from this baseline).
  The `callhook` primitives are real and already tested (`callhook.rs:142,164,297`), but C5
  passes by testing a function the design does not call. NOT A CONTROL for this design until a
  builder is identified. Keep the existing callhook tests; do not count C5 as design evidence.
- C8 (partial build/bind): no completion edge for a SET of builders (refute B P1-6). The
  whole-span hash (`draw.rs:5187`) protects the FRESH-table path, but `table_entry` hashes ONE
  32-byte record (`:4940`), not the span, so a partial table on the NON-fresh path is not caught
  by the hash. Corrected: either identify one builder with a verified entry/return, or define
  completion per range as "no write since the bind's begin" with a per-range last-write stamp,
  or REFUSE to serve ranges built by more than one covered writer. Control
  `partial_table_non_fresh_path_not_hash_caught` (section 3, B P1-6).
- C9 (GPU landing): names the WRONG memory. The refusal's target was "the ring is GPU-RO", but
  tables are in shader heaps. Corrected: name the reservation class of the descriptor heap
  (MEM-A29/A30 GPU-RO protection; PB-13 the H_Lim) and test the refusal against a real
  GPU-writable/landed heap backing, not the ring. Control `gpu_landed_heap_table_not_served`
  (must-fail: a declared landing into a heap backing is served from the CPU stamp; positive:
  refuse, fail closed to re-read). Count declared landings per cached backing.
- C11 (check-then-protect): no named lock. The existing guard is `mirror`'s
  `self.made.lock(index)` (`descriptor/host.rs:4153-4163`), INSIDE the function a cached path
  skips; the design's validation reads (`draw.rs:4940,5097`) are unlocked. Corrected: name the
  lock: the cache validation takes `self.made.lock(index)` (or the heap slot-stripe lock)
  before reading the record and validating, for every served bind; writer stamp stores Release,
  serve re-reads the stamp after preparing (or holds the lock across validation+serve). If that
  lock is too expensive, the cache cannot serve the non-fresh path; restrict it to the
  fresh-table path where the whole-span hash is the check. Control
  `write_between_stamp_and_serve_is_caught` (write injected on another thread). Enumerate the
  writer classes excluded: any title recording thread (WT-A1), the builder on another thread,
  the lane's give-back/take, the GPU landing (S7, invisible, refused).
- S1-S9 enumeration: KEPT, with S6 re-filed (above), S4 completion corrected (C8), S9 CBV
  hit-path corrected (A P0-3: re-run the CBV branch on every hit or exclude CBV tables from slot
  reuse). S2 (view generation) remains SUFFICIENT with the S1 caveat (bind re-validates
  `view_at` under the slot lock). S7 (GPU landing) remains SUFFICIENT by refusal, U_Lim on the
  class map. The K1-K8 classification is KEPT unchanged (all I_Lim/U_Lim, PB-13 the only H_Lim).

---

## 8. THE JUDGEMENT PLAN (for MAX; agents never launch or wait on a run)

- ONE count exe, ONE shop launch. Not the design's "one merged exe with all switches off then
  the count" (refute B P2-2 contradiction). The count exe carries `VICTORY_DESC_TABLE_COUNT`
  (default off) + the sensitivity diagnostic (default off). First phase all-new-off
  (byte-identical baseline); then count-on; then the sensitivity phases (6.3), paired.
- A SEPARATE candidate-lever exe (the SAME_ENTRIES hash set, 5a) and its OWN shop A/B only IF
  the count opens it (6.6 bars met). Never in the count exe.
- Spot: the canonical SHOP front (-2029.14, -5326.99, 5.98, 0), noon, 256 lists, save data-9376
  (memory: measurement-spot-shop-front). MATCHED DRAWS (ab.py fit), gameplay camera held,
  teleport each phase. The 190231 numbers are RATIOS from a diagnostics arm, not the verdict
  baseline; re-read the lane split and the tables lap on THIS count exe, both arms.
- The arm carries the substrate as the launcher sets it (THIN=1, relay default 2 => the behind
  lane live; do NOT set VICTORY_RELAY=1). Note 190231 ran unified_back=0; the count should run
  the SHIPPED default (unified_back=1) unless MAX deliberately matches 190231's arm, and label
  which.
- Which lines answer it (grep the first 60 s; a missing line is UNKNOWN, never 0; STOP-RUN/void
  if one is missing): M1' tables lap split + per-thread max/argmax + same_note drops; the lane
  own-go/recording-wait/card-wait split; the title room AND presents waits; the sensitivity
  frame deltas per phase; the reuse split (record). The census (M5) is NOT in the go path.
- Decision (MAX reads): apply 6.6. If the lookup is below threshold OR the sensitivity is null:
  CLOSE the descriptor-table perf area ("nothing above the noise floor", 5c), record the
  verdict, refer the heap-sync waited part to DESC-SITES / master-plan step 3. If both bars
  hold: design the hash-set one-commit lever (5a) with its own independent refute, then build
  behind a switch (default off), then the separate shop A/B at matched draws.
- Locks/runs (CLAUDE.md): before the measured run `tools\lock wait-idle --gate 20 --owner MAX`;
  GAME-LOCK while it runs; recorder ON; end as soon as answered (STOP-RUN). Builds through
  `tools\lock run`. Tests via `python -I tools/check.py`. Ledger: `ledger.py seen` before
  queueing; ingest-run + a verdict row after. PERFORMANCE track only; the PB-18 correctness
  work is its own launch, not credited ms.

---

## 9. PROVENANCE AND WORDING CORRECTIONS

- Run 190231 = diagnostics count exe `0f59631f1 (max/count-launch)`, `VICTORY_PACE_COUNT=1` +
  `VICTORY_L0_RING_COUNT=1` + `VICTORY_GPU_RO_LEAVES=1`, throttle phases, `prep_split=0`,
  `unified_back=0`, draws 5419-5537 NOT matched. Label it a DIAGNOSTICS arm; quote only ratios
  and structural facts; restate any prize against MATCHED DRAWS at the shop on the current
  baseline (`8c2ad1e` or the shipped default). (Refute B P1-10.)
- Units: the contributor's estimator is 12-16 US per bind (THEIRS, illustrative), NOT ms. The
  design's "12-16 ms" (lines 69, 835) is a 1000x error. One unit, one label, everywhere. The
  measured make is 0.66 MS/frame; the pool average is ~2.9 US/call (123.9 ms / 42,337). (W1,
  refute B P1-9.)
- Title waits: quote BOTH "0.0 ms for room" AND "~19 ms at presents" wherever the 0.0 is used;
  a reader must not conclude the title is not waiting. (Refute B P2-4.)
- Citations corrected (refute A P2-1, B P2-1): `callhook.rs` is `victory-loader/src/`, not
  victory-hle. The content hash is `draw.rs:5092-5104` (the RecordHash loop); `:5187` is the
  making loop over 0..n (both cover the span, but cite the right one). `descriptor/host.rs:278`
  is the `made: Made` field; `record_key` is at `:704`. Our representation's write sites are
  `descriptor.rs:1492-1494` (`record()`), where A P0-2 lives. `prepsplit.rs:665` is `take()`;
  the per-draw parts print is `:782` at level >= 2 (`:781`). `thin.rs` is `list/thin.rs`;
  `:322-325` is the thread-count parse, `:378` the all-thread sum (no per-thread max).
  `readcensus::record` also has a live site at `texture.rs:1590` (B named only the host sites).
- The "ring-backed descriptor memory" phrase (design 1.1) and "the ring is GPU-RO" (S7) are
  WRONG for tables: they are in SHADER_HEAPS (925.7 MiB), not the 27 MiB ring. (W5, refute B
  P0-4/P2-5.)
- L5: the four mutants live in a module that does not exist; "machine-checkable" is a PLAN. The
  obligation is STATED, not proven. Nothing is L5. (Refute B P2-6.)

---

## 10. MASTER PLAN STEP 6, UPDATED

`ZEROCOPY-MASTER-PLAN-1.md` step 6 is amended (edit applied to that file): it must NOT assume
the builder hook is viable. The descriptor-table-builder-hook sub-lever is WITHDRAWN as a perf
claim (this revision). Step 6's FIRST sentence (the guest's own small copies ~8 ms for under
0.5 MB, block 1e8649f) is a DIFFERENT cost from descriptor translation and remains open; this
design never addressed it. The honest residual descriptor lever is the within-list memo's own
lookup cost (5a), count-first, and the heap-sync waited part (5b) belongs to step 3 / DESC-SITES.
The reconciliation bullet is updated to record the withdrawal and point at the residual.

---

## 11. WHAT REMAINS UNKNOWN (U_Lim, named; nothing declared impossible)

- U1. The SAME_ENTRIES lookup ms ceiling (5a): the comparison count is measured-derived (~7M/
  frame), the ms is unmeasured (the tables lap is absent from the 190231 arm). M1' decides.
- U2. Whether ANY pool-side table work is on the critical path: the lane's recording-wait
  attributable to table work, and the sensitivity slope. Unmeasured; 6.2/6.3 decide. This
  bounds ALL pool-side table levers, not just 5a.
- U3. The per-thread distribution of table work (max/argmax): whether one thread's tail gates a
  Recording. New code (6.1); unmeasured.
- U4. The cross-list residual after `quick`: <= 2,562 binds before quick, the quick-hit share
  unmeasured. Bounded ~0.5-0.8 ms all-thread (U_Lim arithmetic). Below noise; withdrawn.
- U5. The heap-sync waited part's sensitivity (5b): whether reducing the ask moves the ~0.6-0.9
  ms waited. Referred to DESC-SITES / step 3; unmeasured here.
- U6. The builder identity and stamp coverage: not a single verified RVA; HEAP_HOOKS 340 absent
  from this baseline; the third ring release site (OP-9) unhooked. Moot for the withdrawn cache;
  U_Lim if ever revived.
- U7. The L5 refinement obligation: STATED, not proven; the pure module does not exist. Nothing
  L5.
- U8. The guest's own small copies ~8 ms (master-plan step 6 first sentence): a different cost,
  not addressed by this design, open.

---

## 12. HANDBACK

- Revision path: `W\DESC-TABLE-HOOK-REVISION-1.md` (this file). Documents only; no code, build,
  run, push, subagent, or worktree edit. Master-plan step 6 amended in
  `W\ZEROCOPY-MASTER-PLAN-1.md`.
- Verdict: WITHDRAW the builder-hook / cross-list-cache lever as a perf claim (W1-W6). DO NOT
  BUILD the live cache (I_Lim cost/coverage, not impossibility). BUILD A MINIMAL COUNT ONLY
  (section 6), conditional on the corrected spec, to size the residual lookup lever (5a) and
  settle the critical-path question (U2). If nothing clears the noise floor, CLOSE the area
  (5c).
- Verified decisive findings (section 1): the third memo `quick` (on by default, cross-list,
  generation-validated); the 0.66 ms make ceiling and 95.2 percent banked reuse (<= 2,562 new
  binds); the lane does not translate tables; M5 blind twice (raw reads + SHADER_HEAPS not
  ring); Coz absent; 190231 a diagnostics arm with unmatched draws. All CONFIRMED in code and
  log, with range corrections noted.
- P0/P1 closure table for BOTH refutes (section 3), each with a named failing test and its
  positive control; closures marked WITHDRAWN / CORRECTED / CARRIED.
- Re-scoped residual (section 5): (a) SAME_ENTRIES lookup -> hash set, the surviving candidate,
  ceiling unmeasured but plausibly material, critical path unknown; (b) heap sync referred to
  DESC-SITES/step 3, critical-path part ~0.6-0.9 ms waited; (c) nothing above the noise floor,
  the honest fallback.
- Corrected counter spec (section 6): M1' split + own timer + per-thread max + lap-live control;
  lane split gating; per-bind inflation sensitivity (2/5 us per fresh-table call, 0.2/0.5 us
  per entry bind) replacing bar (ii); reuse split for the record only; M2/M3/M4 corrected and
  dropped from the go path; M5 corrected and dropped (second-order withdrawn); "material"
  numeric (lookup >= 1.0 ms all-thread AND sensitivity frame delta >= 0.8 ms); noise floors
  0.4-0.8 same-launch / ~3 ms launch-to-launch.
- Controls fixed (section 7): C3 re-filed to heap reuse, C5 vacuous in stage 1, C8 completion
  edge / non-fresh single-record hash, C9 names the shader-heap class, C11 names the slot lock.
  S1-S9 and K1-K8 kept.
- Provenance corrected (section 9): 190231 diagnostics arm, units us/bind not ms, room AND
  presents, citations, SHADER_HEAPS not ring, L5 a plan.
- What remains UNKNOWN: U1-U8 (section 11).
- Next per CONDUCTOR: MAX reads this revision; if the minimal count is judged worth one cheap
  shop launch, build it (count only, corrected spec), review the diff independently, MAX reads
  it, ONE count exe + ONE shop launch (count + sensitivity phases). The hash-set candidate (5a)
  gets its own design + independent refute + separate A/B only if the count opens it. No
  builder hook, no cross-list cache, no GPU-local claim. The withdrawal is a corrected estimate,
  not a wall; PB-13 remains the only H_Lim.
