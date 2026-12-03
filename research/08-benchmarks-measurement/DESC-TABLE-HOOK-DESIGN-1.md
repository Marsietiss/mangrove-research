# DESC-TABLE-HOOK-DESIGN-1: translate at production, consume at submission (descriptor-table builder hook)

Design sub-agent, 2026-12-02. Documents only: no code, no cargo, no game, no subagent, no
worktree edit, no network write. Architectural direction (user, named): TRANSLATE AT
PRODUCTION, CONSUME AT SUBMISSION. The guest builds the table; we translate once at
publication and retain the translated representation BY GENERATION; draws reuse it; the
submitting side stops re-interpreting guest memory and starts receiving prepared work.

Code baseline read-only: `build-l5-pb14` at `8c2ad1e` (base `9207eb3`). Every `file:line`
below was read in THAT worktree unless it names another tree. The graph snapshots
(`docs/graph/src-current`, `docs/graph/notes`) are of other trees; they supplied candidates
and topics, and every line used was re-checked in the baseline. `placepool.rs` is NOT in this
baseline (it lives in `build-ringbook`); nothing here depends on it.

## Sources, in the user's order (holy-grail rule), and why any was skipped
- graphify-notes: topic query (descriptor table builder hook / bind.tables / HEAP_HOOKS /
  callhook). Surfaced the prior desk work that bounds this design: DESC-SITES-1,
  SUBMIT-DESCRIPTOR-DESIGN-1 and its refutes, the ring-route and instruction-book designs,
  the existing table switches. Used.
- graphify-code: query for the bind/translation path (Shadow, tables, descriptor, ring).
  Used for candidates only; it is a snapshot of another tree, so every line was re-read in
  `build-l5-pb14`. Not used for line numbers.
- graphify-kit: not queried separately. The console guarantees needed here are already in our
  own contract set (`docs/contracts/{GX,CP,DS,TX}.md`, repo `docs/contracts/zero-copy.md`
  PB-1..22, kit 10.0.26100.9661, own words, rule ids). The kit graph would add no console
  promise that changes a cost or a dependence question; the dependence question is answered
  from OUR code, not the kit. Said per source.
- Exa: not used. The facts needed (x86 store ordering, our translation dependence, our thread
  layout) are local: the contract set, the baseline code, and our own measured runs. No
  driver/D3D12 behaviour question remains that the offline spec mirror or the contracts do
  not already answer. Exa MCP is also down (AGENTS.md). Said per source.
- Files by hand after the graphs: `callhook.rs`, `ringhook.rs` (victory-hle), `descriptor.rs`,
  `descriptor/host.rs`, `draw.rs`, `prepsplit.rs`, `perf.rs`, `readcensus.rs`, `thin.rs`,
  `queue/behind.rs`, `host.rs` (epoch), `l0_span.rs`; the contracts; OP-4/OP-7/OP-9;
  ZEROCOPY-COMPARE-1; RING-ROUTE-DESIGN-1 rev2; INSTRUCTION-BOOK-DESIGN-1 rev2; DESC-SITES-1
  and DESC-SITES-REFUTE-B; SUBMIT-DESCRIPTOR-DESIGN-1 and REFUTE-B; the WORKBOARD tail.

Statement labels: KIT = console guarantee (contract set, own words, rule id); MEASURED = our
run/canary (run named); CODE = read in the baseline tree (file:line); THEIRS = contributor or
reference line, unverified here; GUESS = host rule or projection with no axiom/measure.
Limitation labels (HARD rule): H_Lim proven hardware/architecture; I_Lim implementation;
U_Lim understanding. Default I_Lim/U_Lim. PB-13 stays the only H_Lim. Nothing here is
declared impossible.

---

## 0. Short answer (read this before the prize)

1. THE KILLER IS REAL BUT NOT FATAL TO A NARROWER LEVER (CODE, section 1). Our bind-time
   translation is NOT a pure function of the table bytes. It depends on (a) the host view
   GENERATION named by each record (`view_at` refuses a record whose generation is no longer
   current), (b) the BIND CONTEXT (which shader stage reads which entry, the root constants
   that pick computed indices, zero-view forcing, SRV vs UAV kind), (c) the list EPOCH, and
   (d) for constant-buffer entries the underlying data copied at submit. Therefore
   "translate once at write, cache keyed on table contents alone" is INVALID, exactly as the
   user warned. No contents-only key fixes it.
2. THE LEVER THAT SURVIVES is narrower: a write-time STAMP plus a cross-list cache keyed on
   (content generation, the view generations it resolved to, the reader, the epoch-relevant
   context), VALIDATED at bind. The content-dependent part of this already exists WITHIN a
   list (`fresh_tables` memo, `table_same`); the new work is (i) stamping writes so an
   unchanged table need not be re-read/re-hashed across lists, and (ii) carrying the
   resolution across lists where the dependencies are provably unchanged. This is a
   refinement of the existing memo, not a replacement of bind-time translation.
3. THE PRIZE IS ON THE LANE, NOT THE SUBMIT THREAD AND NOT THE POOL SUM (MEASURED, section
   8). Run 190231 (shop): the translation pool did 42,337 calls in 123.9 ms ALL-THREAD
   (~15.5 ms/thread over 8 threads), while the behind lane worked 39.3-40.4 ms of a 39.7 ms
   frame and the title waited 0.0 ms for room. The lane is the near-saturated thread; the
   pool is parallel and may not be the limiter. Cutting pool CPU can be 0 frame-ms. The
   contributor's 12-16 ms estimator is GUESS/illustrative and is NOT a frame prize.
4. RECOMMENDATION: BUILD THE COUNT ONLY (stage 1, section 3). The dependence counter
   (section 1.3) decides whether the narrower lever exists at all; the generation ratio and
   the lane-wait split decide whether it pays. Do not build a builder hook, a cache, or any
   live switch before those numbers land. This matches the standing verdicts on the sibling
   levers (DESC-SITES DO-NOT-BUILD on its own go rule; SUBMIT-DESCRIPTOR stages 1-4 parked,
   count only).
5. SECOND-ORDER GPU-LOCAL IS CONDITIONAL, NOT CLAIMED (section 8.3). Removing our CPU ring
   reads could reopen GPU-local placement only if the remaining-reads census shows descriptor
   translation is the LAST substantial consumer reader of the ring. The census decides; we
   do not assert it. PC-memory direct-read stays the banked comparison.

---

## 1. THE POTENTIAL KILLER, DETERMINED FIRST (CODE)

Question (user): does translation depend ONLY on the table contents, or also on binding
context or descriptor-heap generations that can change independently of the table bytes?
Answer determined from the baseline code, before any prize estimate.

### 1.1 What bind-time translation actually does
The bind path calls `State::tables` per shader stage (`draw.rs:2436`, timed by
`lap.part(part::TABLES)` at `:2438`). `tables` (`draw.rs:4991`) and the per-entry
`table_entry` (`draw.rs:4923`) do, for each table entry:
- read the record words from title memory: `descriptor::view(handle)`
  (`descriptor.rs:1552`) reads `[tag, i, generation]` at the handle, then `view_at(i,
  generation)` (`descriptor.rs:1528`); `record_at` (`:1542`) reads the raw words;
  `table_entry` reads `[u64;4]` at the handle (`draw.rs:4940`). These are the CPU reads of
  the ring-backed descriptor memory.
- resolve the record to a host view: `view_at` (`descriptor.rs:1528-1538`) returns the view
  ONLY IF `*current == generation` (`:1533`) for the ordinary kind, or the constant/placed
  variant. The handle `[VIEW_TAG, i, generation]` is our own representation written into the
  guest slot at Create*View / CopyDescriptors (`descriptor/host.rs:704`, record identity at
  `:278`).
- make the host descriptor: `host.mirror(index, handle, for_draw)`
  (`descriptor/host.rs:4119`) or `host.make_at` (`draw.rs:5275`), plus `readable(list, kind,
  &view)` (residency/readiness, e.g. `draw.rs:5280`).

### 1.2 The four dependencies (each CODE, each changes independently of table bytes)
- D1 HOST VIEW GENERATION. `view_at` gates on `*current == generation`
  (`descriptor.rs:1533`). When the title destroys/recreates a view, the current generation
  moves (PB-4); the SAME table bytes then resolve to `None` (null) or a different view.
  `host.mirror` re-reads the record UNDER the slot lock precisely because the title may have
  written over it (`descriptor/host.rs:4154-4163`, the CC1-CC4e stale-record shirt bug). A
  cache keyed on table contents alone would serve a stale view after a generation move.
  THIS IS THE DESCRIPTOR-HEAP-GENERATION DEPENDENCE THE USER NAMED. It is real.
- D2 BIND CONTEXT. The translated span and selection depend on the reader:
  `selected` indices are computed from ROOT CONSTANTS via `self.user_value(...)`
  (`draw.rs:5067-5074`); the span `n` from `group.max_dword` and `selected` (`:5079`); the
  memo `reader` key is `(plan ptr, plan.direct.len(), STORES.get(), TESTED_DEPTH.get().0)`
  (`:5106`); zero-view forcing (`zero`, `:5099-5101`, `:5191`) and SRV/UAV kind
  (`:4938`, `:5124`) differ per draw. The same table bytes bound by two shaders, or with two
  root-constant values, translate differently. THIS IS THE BINDING-CONTEXT DEPENDENCE. Real.
- D3 LIST EPOCH. The memo is epoch-gated: `known.epoch == list.epoch()` (`draw.rs:5113`),
  `same_known(list.epoch(), key)` (`:4944`). `HostList::epoch` (`host.rs:12990`) bumps on
  `changed_something` (`:12985`). `fresh_tables` is cleared per list (`draw.rs:970`,
  `:1603-1617`). So today the content memo lives only inside one list at one epoch.
- D4 CBV UNDERLYING DATA. A constant-buffer entry's data is copied at submit
  (`list.snapshot_placed_constants` / `scratch_held` / `defer_constants`,
  `draw.rs:5258-5272`), not at table-write. The table bytes (the CBV record: address+size)
  can be identical while the data they point at changes between draws. The existing memo
  copies the constant data at submission either way (`draw.rs:4984-4986` doc).

Conclusion (CODE): translation = f(table contents, view generations, reader/context, epoch,
CBV data at submit). A contents-only cache key is INVALID (D1, D2, D3, D4 each break it).
The user's killer condition is satisfied for the NAIVE form. The lever is not dead, but it
is NOT "translate once at write and be done"; it is "stamp at write, validate-and-reuse at
bind keyed on the full dependency tuple". The existing `fresh_tables`/`table_same` memos
already implement the content+reader+epoch part WITHIN a list; the builder hook's only
genuinely new value is the write-time STAMP that lets an unchanged table skip re-read/re-hash
ACROSS lists, plus carrying the resolution across lists where D1-D4 are provably unchanged.

### 1.3 The counter that measures the dependence (stage 1, decides if the lever exists)
Per frame, at the bind path, count over all table binds:
- `dep_viewgen`: binds where the table content hash is UNCHANGED from the last bind of that
  table VA, but at least one record's `view_at` generation is no longer current (D1 fired).
  These are binds the naive contents-only cache would get WRONG. If `dep_viewgen` is a
  material share, a contents-only key is refuted in our own scene, not just on paper.
- `dep_context`: binds where content is unchanged but the reader key (`draw.rs:5106`) or the
  computed `selected`/`n` differs (D2 fired). The context-dependent part cannot be cached on
  content alone.
- `dep_epoch`: binds where content+reader match but `list.epoch()` moved (D3 fired).
- `dep_cbv`: binds whose table holds a CBV entry whose underlying data changed since the last
  bind (D4; counted via the existing deferred-constant path, not a new read).
- `pure_reuse`: binds where content, view generations, reader, epoch AND CBV data are all
  unchanged: the ONLY binds a translate-once cache may serve. This is the prize population.
Positive control (section 3.4): an injected view-generation move under an unchanged table
MUST raise `dep_viewgen`; an injected root-constant change MUST raise `dep_context`. A
counter that reads 0 without these controls proves nothing.

If `pure_reuse` is a small share of binds, the lever does not exist in a useful form
(the redundancy is not content-stable). If `dep_viewgen`/`dep_context` dominate, the naive
form is refuted and only the full-tuple cache is admissible. This counter precedes any prize
estimate, per the user's order.

---

## 2. CONTRACT MAP FIRST (rule id -> what the design does -> KEPT / SILENT / UNPROVEN + test)

The console contract is question 1. Kit 10.0.26100.9661, own words, rule ids; no kit text
reproduced. Where the kit is silent it is named SILENT and counted, not treated as licence; a
title-visible change there needs the user's sign-off. Our design rule "title wins, told after
every piece" is stricter than the contract where noted.

| Rule | What the design does | Status + its test |
|---|---|---|
| CP-A25 (ordering statement 1: bytes written before the submit call are what that submission reads; CP.md:44,83) | The write-time stamp records a table generation at the guest's store. The bind-time validation must still see every pre-call write. A stamp taken at write is NOT a licence to skip a pre-call write the stamp missed. | KEPT only if the stamp covers every writer (census, section 4) AND bind re-validates. UNPROVEN until the coverage count. Test `stamp_misses_a_pre_call_write_is_caught` (must-fail, section 9). |
| CP-A13 (descriptor heaps are WC, CPU reads slow; "may not skip re-reading a slot without a stamp", CP.md:55,94) | The builder hook IS the stamp the kit does not give. Skipping the bind-time re-read of an unchanged table is a HOST rule STRICTER than the kit: legal only if the stamp is complete and the generations are re-validated. | host rule; needs the census + the dependence counter. Test `unhooked_table_write_forces_reread` (must-fail). This is the same shape DESC-SITES-1 established for heap slots. |
| CP-A2 (read moment SILENT; reading at Execute is our design choice; reading later up to execution legal while no done signal; CP.md:43,82) | Translating at WRITE reads guest memory EARLIER than today's bind-time read. The kit does not promise the read moment. The hazard is the reverse of PB-18's: reading too EARLY and caching a value the guest later changes. | SILENT, counted. The invariant in section 6 makes the early read safe; it is a host rule, not a kit guarantee. Test `early_read_cached_value_changed_before_bind_is_refused` (must-fail). |
| PB-18 (FLIGHT-SNAPSHOT / source-epoch, FROZEN/AMENDED, zero-copy.md:80-190) | PB-18 bounds the source epoch by "told done", not by the submit call. A write-time translation reads BEFORE the submit call, so it is inside the window for the submission that will bind it ONLY IF the cached value still corresponds to the source generation at consumption. The cache must never serve a value the guest changed after the stamp. | KEPT by the generation-validation invariant (section 6), which is the write-time analogue of PB-18's "every copy consumes bytes of its submission epoch". UNPROVEN until the must-fail mutants pass. The cache is NOT a PB-18 route (a/b/c) for GPU copies; it is a CPU-side memo, so PB-18's snapshot/immutable/epoch admission does not directly apply, but its "no unprotected gap between capture and consumption" principle does. |
| PB-4 (generation changes on destroy/recreate, unmap/remap, page replacement; stale lookups invalidated; zero-copy.md:18) | The cache key INCLUDES the view generations it resolved to (D1). A generation move invalidates the cached translation. Handle reuse never turns an old home into a new backing. | KEPT by keying on generation, not address alone. Test `stale_entry_survives_generation_move` (must-fail mutant, section 7). |
| PB-19 (overlap identity: descriptor/table and buffer views sharing backing use one backing identity + generation, exact inner offsets; zero-copy.md:191) | An alias or second view of the same backing must invalidate the cached translation through ANY alias. The cache keys on the backing identity + generation, not the VA alone. | KEPT by reuse of the existing record identity (`descriptor/host.rs:278,704`). Test `invalidation_misses_one_alias` (must-fail mutant, section 7). |
| PB-13 (GPU DMA writes bypass the CPU dirty bit; landings must be DECLARED; zero-copy.md:52) | The only H_Lim. The stamp is a CPU-write notification; it does NOT see GPU landings into the table memory. If a table's backing is ever GPU-written (landing), the stamp is blind and the bind must re-read. | KEPT by refusing to cache any table whose backing is GPU-writable / landed (fail closed). The ring is GPU-RO (OP-9, RING-ROUTE per-part table), so this refusal should rarely fire; counted. Test `gpu_landed_table_is_not_served_from_stamp` (must-fail). |
| GX-A10 / GX-A31 (ordering statement 4: title reuses GPU memory only after a crossed fence; silent half for raw graphics memory and frame events; GX.md:24,45) | Ring reuse: the title gives back and re-takes ring chunks. A cached translation of a table in a reused chunk must be invalidated on reuse. The silent half (GX-A31) means frame events alone may not license reuse; we count, not assume. | KEPT by invalidating on ring give-back/take (the ringbook already hooks these, `ringhook.rs:31-32`). UNPROVEN for the third release site (OP-9: a third release site not hooked). Test `stale_entry_survives_ring_reuse` (must-fail mutant, section 7). |
| GX-A30 (a list starts with no bound state; resource state per resource; GX.md:44) | The cache is keyed per reader/epoch; no cross-list carry of bound state. A new list re-validates. | KEPT (the existing memo already clears per list; the cross-list cache re-validates rather than carries state). Test `cache_carries_bound_state_across_lists` (must-fail). |
| WT-A1 (a title thread may write committed writable memory at any moment, no fault, no wait) | The stamp hook must NOT add a lock or a wait on the title's store path that blocks a legal write. The hook is a few stores + a record, like the DESC-SITES stubs. | KEPT by a lock-free stub (section 5). Test `stamp_stub_blocks_a_title_store` (must-fail, watchdog). |
| MEM-A16 / AL-1/AL-3 (one physical page at many addresses shows the same bytes) | A write through an alias must stamp the canonical backing identity, so all aliases' caches invalidate. | KEPT by keying on backing identity (PB-19). SILENT for the alias the watch does not report; counted. Test `alias_write_does_not_invalidate` (must-fail). |
| Patched title code (host rule "title sees identical results"; kit SILENT on patching) | The builder hook uses `callhook` byte-checked patching; same bytes stored, registers/flags restored. A different guest build is REFUSED, not broken. | KEPT by exact-byte windows (section 4.3), NOT by `hook_entry_scan` alone (which is shape-only). Test `other_build_bytes_refused` (must-fail). |

No title-visible behaviour changes in a SILENT area are proposed by the COUNT stage. The
live cache (later stage) changes our host's freshness, not the title's view, if and only if
the stamp coverage and the generation validation hold; that is stricter than the kit and is
counted, not assumed. Skipping a bind-time re-read in a SILENT area (CP-A2) that the census
does not fully cover would need sign-off; the design fails closed instead.

---

## 3. STAGE 1: COUNT ONLY (the five measurements, the switch, the go/refute numbers)

The contributor's own first step and the user's five measurements, ordered. Count only: no
behaviour change, no cache, no builder hook live. Reuse the counters that already exist; add
only the dependence and generation-ratio counters.

### 3.1 The five measurements
- M1 TOTAL bind.tables TIME PER FRAME. Reuse the prep-split lap stage "tables"
  (`prepsplit.rs:200` names, `:207` TABLES=3, accumulated `:330`, printed per frame `:665`)
  and the existing frame line "descriptor copies per frame: table fills {:.2} ms in {:.0}
  calls of {:.0}" (`perf.rs:1817`, COPY_LISTED `:360`). Report: tables-stage ms/frame,
  table-fill driver-copy ms/frame and calls, per-thread max and mean in the 8-thread pool
  (`thin.rs:322/325`, default 8). The per-bind us figure is READ from these, not assumed;
  the contributor's 12-16 us is THEIRS/unverified (our measured pool average over ALL call
  kinds is 123.9 ms / 42,337 = ~2.9 us/call, run 190231 via SUBMIT-DESCRIPTOR-REFUTE-B:125;
  the tables-only share is what M1 isolates).
- M2 UNIQUE TABLE GENERATIONS vs TOTAL BINDS (the ratio the user calls particularly
  important). A "generation" = a distinct (table VA, content hash, resolved view-generation
  tuple) observed at bind. Count: total table binds/frame; distinct generations/frame;
  re-binds of an UNCHANGED generation (the prize population, = `pure_reuse` of section 1.3);
  binds of a CHANGED generation (no prize). Ratio = distinct generations / total binds. A
  low ratio (many re-binds per generation) means much redundant work; a ratio near 1 means
  almost every bind is a fresh generation and the lever has little to cut.
- M3 HOW OFTEN TABLES ARE MODIFIED AFTER INITIAL CONSTRUCTION. Count, per table VA, the
  number of content-hash changes after the first bind, and the number of binds that observe
  a post-construction change. Distinguish: rewritten in place before any bind (no stale
  risk), rewritten between binds of the same generation (the stale-cache hazard), rewritten
  after the table's last bind (ring reuse). This feeds the stale-cache enumeration (section
  5) and the PB-18/GX-A10 reuse question.
- M4 CONTEXT / HEAP-GENERATION DEPENDENCE (the killer counter, section 1.3): `dep_viewgen`,
  `dep_context`, `dep_epoch`, `dep_cbv`, `pure_reuse`. This decides whether the lever exists.
- M5 REMAINING CPU RING READS AFTER REMOVING DESCRIPTOR TRANSLATION (the census for the
  second-order question). Reuse `VICTORY_READ_CENSUS=1` + `VICTORY_READER_CLASS=1`
  (`readcensus.rs:1-60`): it records every CPU read of title memory by kind (producer:
  refresh/send/compare/land/copy-run; consumer: translation reading descriptors, constants,
  lists, textures, probes). Filter to the ring reservation; count consumer reads/frame and
  bytes, split by reader site. The descriptor-translation consumer reads are the ones the
  hook would remove; M5 reports what REMAINS (constants, lists, textures, probes, and any
  other consumer). This is the census that decides section 8.3, not an assertion.

Keep the unchanged-vs-changed re-bind split (M2) and its sharper form (the generation ratio).
Per-thread attribution throughout (M1 per-thread; the lane wait below) so we know whether the
ms lands on a translation thread, the lane, or the title.

### 3.2 The lane-wait split (the critical-path measurement, from the sibling refute)
The prize is bounded by the LANE, not the pool sum (MEASURED run 190231: lane worked
39.3-40.4 ms of a 39.7 ms frame; pool ~15.5 ms/thread; title waited 0.0 ms for room,
18.4-19.4 ms at presents; SUBMIT-DESCRIPTOR-REFUTE-B:124-127). The lane's job for a
submission is met only when every Recording is done: `settle(Ask::Lists)` calls `r.wait()`
on each recording (`queue/behind.rs:730-732`, verified in baseline; `wait_until` `:750`,
`done` `:759`). So stage 1 also reports:
- the lane thread's wall ms split into CPU vs driver-blocked, and its wait on recordings
  (`Recording::wait`) per frame;
- the title's waits (room, presents) already printed;
- Coz causal frame-ms for the table/descriptor region (`VICTORY_COZ`), on vs off, NOT the
  region duration. Coz cannot shorten a card-bound wait (memory: coz-cannot-speed-card-bound-
  waits); a null Coz delta on a card-bound region is inconclusive, so the lane-wait split and
  an intervene A/B are the decisive evidence, not Coz alone.

### 3.3 The switch (default off, byte-identical)
`VICTORY_DESC_TABLE_COUNT` (launch var, default ""/0 = off). Off: the counters are not
incremented, the dependence probes are not run, the read census stays off; the bind path is
byte-identical to the baseline (one relaxed load of the switch per frame, as the existing
count switches do). On: count only; the bind path still translates exactly as today (the
counters observe, they do not change what is made). No builder hook is installed by this
switch. The read census (M5) is its own existing switch, enabled in the count arm.

### 3.4 Positive control proving the counter is live
- `counter_live`: with the count on, a known table bound twice unchanged MUST raise
  `pure_reuse` >= 1 and total binds >= 2; a table rewritten between binds MUST raise the
  changed-generation count. A no-op counter (always 0) fails this.
- `dep_viewgen_live`: inject a view-generation move under an unchanged table (destroy and
  recreate the view at the same index); the next bind MUST raise `dep_viewgen`. Without the
  injection it must not rise. This proves the killer counter is not blind.
- `dep_context_live`: bind the same table with two different root-constant values; MUST raise
  `dep_context`.
- `census_live`: with READ_CENSUS on, a known descriptor read MUST mark a consumer page of
  the ring; the frame line MUST print a non-zero consumer read count. A zero without this
  control is UNKNOWN, never 0 (the missing-pace-line lesson).

### 3.5 What number justifies building, and what refutes it
Go for the LIVE cache stage only if ALL hold (the project's own go-bar shape, adapted from
DESC-SITES-1 §7 and SUBMIT-DESCRIPTOR-REFUTE-B P0-2):
- (i) `pure_reuse` / total binds >= 0.5 (at least half of binds are content+generation+
  context+epoch stable: there is real redundancy to cut). The user's illustrative 80% is a
  GUESS target, not the bar; the bar is measured.
- (ii) the tables-stage ms/frame is a material share of the POOL, AND the lane's wait on
  recordings (or the lane's own descriptor CPU) moves with it, OR Coz/intervene shows a
  causal frame delta >= the noise floor (~1.2 ms). A pool-only saving with no lane movement
  is CPU-core relief, NOT fps; say so and do not claim frame time.
- (iii) `dep_viewgen` + `dep_context` are small enough that the full-tuple cache invalidates
  rarely (the invalidation cost does not eat the prize); measured, not assumed.
- (iv) count-vs-off prepare delta <= +0.5 ms (the counters themselves are cheap).
Refute (do not build the live cache) if: `pure_reuse` share is small (the redundancy is not
content-stable); OR `dep_viewgen`/`dep_context` dominate (the naive form is wrong and the
full-tuple cache invalidates constantly); OR the tables ms is off the critical path (lane
wait does not move, Coz/intervene null with a card-bound region); OR the stamp census cannot
reach complete coverage (section 4) so CP-A13's "no skip without a stamp" cannot be kept.
The killer counter (M4) is decided FIRST: if it refutes the dependence-stable population,
the prize question is moot.

---

## 4. IDENTIFY THE BUILDER (status: PARTIALLY identified; no guessed RVA)

### 4.1 What is already known in OUR image (CODE / MEASURED offline)
- The ring book hooks (`victory-hle/src/ringhook.rs`, `VICTORY_RING_BOOK`, default off,
  `:59`): the allocator slow paths `+0x4d9f450`, `+0x4e32460` (`:30`); the chunk pool take
  `+0x5c280` (`:31`); the two give-backs `+0x1f75eb0`, `+0x24749d0` (`:32`); the per-pass
  writer `+0x325b4f0` (`:33`), whose three thread-local arrays (records 24 B, words 4 B,
  transforms 48 B, `:47-55`) say what moved. These are RING writers, not specifically the
  descriptor-table builder.
- DESC-SITES-1 (§2, MEASURED offline byte-compare against our image
  `victory-image-b99f876b...dll`, sha baa00534...): nine descriptor-heap store/copier
  windows, all MATCH: graphics filler `+0x4d9efd0` (stores S1/S2/S3), compute filler
  `+0x4eec8e0` (S4/S5/S6), the 128-byte copy C128 `+0x4d9f25f`, and the two table copiers
  C1 `+0x4d9f37d` / C2 `+0x4d9f540` (both `call` the title memcpy `+0x5f40560`). These are
  the writers of the descriptor RECORDS into the heap whose ranges the tables name.
- The descriptor-heap STORE hooks the contributor calls "HEAP_HOOKS (340 places)" are NOT in
  this baseline. CODE: no `HEAP_HOOKS` anywhere in `build-l5-pb14/crates`. They exist in
  `build-up4526` (commit `99558945d`, `crates/victory-gpu/src/heap_hooks.rs`,
  `victory-loader/src/{descriptor_sites,heap_sites}.rs`) and in the reference
  `ref/wt-memory-source-20261202/.../wt_native`. THEIRS for this baseline: the baseline's
  heap mirroring is the per-round heap-sync SCAN (`descriptor.rs` sync_heaps) plus the
  bind-time `mirror`, not store hooks. The contributor's "already hooked ... descriptor-heap
  stores (340 places)" describes another line, not `8c2ad1e`. This matters: the design cannot
  assume heap-store stamps exist in the baseline.

### 4.2 The builder is NOT uniquely identified (honest status)
The "table builder" is the guest function (or set) that writes the table's descriptor records
into the ring-backed heap range that `Root::Table` names and `heap_of` resolves
(`draw.rs:2108`). In our code a table IS a range of a descriptor heap (`table_entry` resolves
`handle = table + offset*4` to a heap index, `draw.rs:4927-4931`), so the "builder" is the
heap filler/copier machinery for that range, overlapping the DESC-SITES windows and the
per-pass writer. It is NOT a single named function we can point at with a verified RVA today.
The contributor's "census found 115 writer functions" is THEIRS (not in our notes; our
`titlewrite::LEARNED` is not a full writer census, INSTRUCTION-BOOK-DESIGN-1:296). We do not
guess an RVA.

### 4.3 The census that would find it (stage 1 extension, before any hook)
- Correlate reads to writers: for each ring range the bind path reads (M5 consumer reads,
  `readcensus.rs`), find the guest writer RIPs that wrote it, via the titlewrite fault book
  (rip recorded on guard faults) and the write-site census (`victory-loader/src/write_sites.rs`).
  The DESC-SITES count already classes changed-not-marked records by page and word0; extend
  it to name the writer function per table range.
- For each candidate builder function, check whether a byte-checked entry/return hook is
  feasible: `callhook::hook_entry` (`callhook.rs:164`) needs an exact prologue byte window;
  `redirect_call` (`:142`) needs the 5 bytes to be exactly `call target`; `patch_bytes`
  (`:297`) needs exact expected bytes. `hook_entry_scan` (`:281`) is SHAPE-ONLY (it copies
  any parseable straight-line prologue of 5..32 bytes, `PROLOGUE_MAX:182`), so it does NOT
  refuse a different build whose prologue happens to parse. For a builder hook whose stub
  INTERPRETS arguments/state, shape-only is insufficient: a different build could be hooked
  with wrong semantics. Therefore the builder hook must use an EXACT byte window (the
  DESC-SITES all-or-none rule: compare every window at load, patch none if any differs), plus
  an image-hash gate. This is the byte-check refusal control (section 9).
- Coverage gate (CP-A13): the stamp may replace the bind-time re-read only when the census
  shows ZERO dangerous misses (every writer of every cached table range is hooked or marks).
  DESC-SITES-1 §0 found six stores alone leave 150-300 records/frame unattributed (THEIRS),
  needing memcpy hooks and more writers. The same completeness bar applies here; until the
  census is clean, the cache fails closed to the bind-time re-read.

---

## 5. THE TRANSLATE-ONCE MECHANISM (cache, key, invalidation, stale enumeration)

### 5.1 What we cache, keyed on what
Cache entry (the translated representation retained BY GENERATION):
- key: `(backing identity + generation of the table range [PB-1/PB-19], content hash of the
  record words, the tuple of resolved view generations [D1], the reader key [D2: plan,
  direct count, STORES, TESTED_DEPTH], the epoch-relevant context [D3])`. NOT the VA alone,
  NOT the content hash alone.
- value: the resolved view identities `(i, generation)` per slot, the pre-made host descriptor
  slot indices (where the host heap slot is still valid), the span `n`, and the CBV
  address/size (the DATA is still copied at submit, D4; the cache never stores CBV data).
- The cache is a refinement of `fresh_tables` (`draw.rs:816`) carried ACROSS lists, gated by
  the write-time stamp. Within a list the existing memo already does this; the new value is
  cross-list reuse of an unchanged, generation-stable, context-stable table.

### 5.2 Invalidation (what makes a cached translation stale, and how each is detected/refused)
Full enumeration (the correctness core; no hand-waving):
- S1 IN-PLACE REWRITE of the table by the guest after we translated it. Detected by: the
  write-time stamp (the builder hook records a new content generation on every store to the
  range) AND a bind-time content-hash re-check against the stamped generation. If the census
  misses a writer (section 4.3), the stamp is blind; the bind-time re-read is the backstop and
  the cache fails closed (CP-A13). Must-fail mutant: a stale entry surviving an in-place
  rewrite (section 7).
- S2 DESCRIPTOR-HEAP SLOT / VIEW GENERATION CHANGE underneath the table (D1). The record words
  are unchanged but `view_at` generation moved. Detected by: the cache key includes the
  resolved view generations; bind re-validates each against `*current` (`descriptor.rs:1533`).
  A generation move invalidates. Must-fail mutant: contents-only key when the heap generation
  changed (section 7).
- S3 ALIAS or SECOND VIEW of the same backing (PB-19, MEM-A16). A write through another VA of
  the same physical page. Detected by: keying on the backing identity + generation, not the
  VA; any alias write stamps the canonical identity and invalidates all aliases' entries.
  SILENT for an alias the watch does not report; counted, fail closed. Must-fail mutant:
  invalidation missing one alias (section 7).
- S4 INCREMENTAL BUILD across several stores (a table written entry by entry). A translation
  taken mid-build sees a partial table. Detected by: the stamp records a generation only when
  the builder's write window completes (the return catch, `callhook::after_stub:309`), not on
  every store; a bind that arrives before the completion stamp re-reads (fail closed). The
  content hash covers the WHOLE span `0..n` (`draw.rs:5187`, descriptor arrays included), so a
  partial table hashes differently and is not served as the complete one. Must-fail: a bind
  reading a partially written table is served the partial translation (section 9).
- S5 BIND READING A PARTIALLY WRITTEN TABLE (the title binds before it finished writing).
  This is the title's own race (CP-A25 freedom for post-call writes); but a pre-call partial
  write must be seen. Detected by: the bind-time re-read of the record words under the slot
  lock (`descriptor/host.rs:4163`, the existing CC1-CC4e guard) is KEPT for any table whose
  stamp is not complete-and-current; the cache never serves a stamp older than the last
  observed store. Must-fail: section 9.
- S6 RING REUSE (give-back and re-take of the chunk holding the table, GX-A10). The same VA
  later holds a different table. Detected by: invalidation on the ringbook give-back/take
  hooks (`ringhook.rs:31-32`); the backing identity + generation (PB-4) changes on reuse.
  UNPROVEN for the third release site not hooked (OP-9); until covered, fail closed. Must-fail
  mutant: a stale entry surviving ring reuse (section 7).
- S7 GPU LANDING into the table backing (PB-13, the H_Lim). The stamp is a CPU-write
  notification and is blind to GPU DMA. Detected by: REFUSE to cache any table whose backing
  is GPU-writable or has a declared landing; the ring is GPU-RO so this should rarely fire,
  counted. Must-fail: section 9.
- S8 EPOCH / CONTEXT MOVE (D2/D3). The reader, root constants, zero forcing, or epoch changed.
  Detected by: the key includes them; a mismatch is a cache miss (re-translate), not a stale
  serve. This is not a correctness hazard if the key is complete; it is a prize reduction.
- S9 CBV DATA CHANGE (D4). The table bytes are unchanged but the constant data moved. The
  cache never stores CBV data; the submit-time copy (`defer_constants`) always runs. Not a
  stale hazard for the cached translation; counted so the prize is not overclaimed.

### 5.3 The stamp stub (lock-free, title-visible-identical)
Like the DESC-SITES stubs: the builder hook stores the same bytes the guest wrote, then
records (content generation, backing identity, resolved-view-generation snapshot) into a
leaked cell, with NO lock and NO call on the title's store path (WT-A1). The return catch
(`after_stub`) finalizes the generation when the builder completes. The bind path reads the
stamp with an Acquire load and re-validates. The stub's exact byte window is checked at load
(all-or-none); a different build is refused (section 4.3).

---

## 6. THE ORDERING QUESTION (read too EARLY; the invariant and its must-fail)

PB-18 (revised) makes a LIVE read legal only if the guest cannot have been told done before
the card read. Here the concern is the REVERSE: translating at WRITE reads guest memory
BEFORE the bind, and caches a value the guest may later change. The early read is not a
PB-18 source-epoch violation by itself (it is a CPU memo, not a GPU copy), but it creates a
stale-cache hazard if the cached value outlives the source generation it was taken from.

INVARIANT (the refinement obligation, stated as a property, not prose):
For every cached translation T served to a bind B of submission S, T corresponds to the
CURRENT source generation of every byte and every view it resolved, at the moment B consumes
it. Formally: `serve(T, B) => gen(T) == current_gen(backing(T)) AND forall record r in T:
view_gen(r) == current_view_gen(r) AND content_hash(T) == hash(bytes(backing(T)) at B) AND
reader(T) == reader(B) AND epoch_context(T) == epoch_context(B)`. A write after the stamp
moves `current_gen` or the content hash; a view destroy/recreate moves `current_view_gen`;
either makes the implication false, so T must NOT be served (re-translate instead).

This is the write-time analogue of PB-18's "no unprotected gap between capture and
consumption": the protection here is the generation validation at bind, and the stamp is the
capture. Check-then-protect is forbidden (PB-18): the bind must validate the generation UNDER
the same lock/order that makes the record read consistent (`descriptor/host.rs:4153-4163`
already re-reads under the slot lock for exactly this reason), not check the stamp and then
read the bytes in a separate unprotected step.

MUST-FAIL control: `early_read_cached_value_changed_before_bind_is_refused`. Translate a
table at write (stamp generation G); the guest rewrites it (generation G+1) before the bind;
the bind MUST NOT serve the G translation. A design that serves it fails. The positive
counterpart: an unchanged table (generation still G) IS served (the prize). A second
must-fail: `view_generation_moved_under_unchanged_bytes_is_refused` (D1): the table bytes are
identical but a named view was recreated; the bind MUST re-resolve, not serve the old view.

What is NOT claimed: this invariant does not make the ring GPU-local-safe (section 8.3), and
it does not discharge PB-18 for any GPU copy route. It is a CPU-side memo correctness
property only.

---

## 7. L5 METHODOLOGY REUSED: the refinement obligation (machine-checkable vs UNKNOWN)

Same shape as the PB-14 result (`l0_span.rs`: a `cfg(verus)` ghost twin verified against an
architectural spec over unbounded integers, exec token-identical both configs, `proof!` stub
expands to nothing off). Reused here as a REFINEMENT obligation, not a claim of verification.

- ARCHITECTURAL SPEC (unbounded integers where applicable): an abstract cache state mapping
  backing identity -> (content generation, view-generation tuple, reader, epoch context,
  translated value), over unbounded Nat/int for generations and addresses (no u64 overflow in
  the spec, as `l0_span.rs` bounds `start+len` by 2^32 over unbounded math). The spec of
  `serve`: returns the cached value ONLY IF the obligation of section 6 holds against the
  abstract current state; otherwise returns "re-translate".
- ABSTRACTION FUNCTION (concrete -> spec): from the concrete cache cell (the leaked stamp
  cell, the `fresh_tables`-style map, the host heap `quick`/`made` arrays
  `descriptor/host.rs:4144/4165`) to the abstract mapping. The concrete content hash
  (`RecordHash`, `draw.rs:5093`) abstracts to the content generation; the concrete
  `*current == generation` check (`descriptor.rs:1533`) abstracts to `current_view_gen`.
- UNIVERSALLY QUANTIFIED OBLIGATION: forall cached T, forall bind B consuming T:
  `serve(T,B) => gen(T) == current_gen AND view_gens(T) == current_view_gens AND
  content(T) == current_content AND reader/epoch match`. Stale entries NEVER survive
  invalidation or ring reuse: forall invalidation event e (in-place rewrite, generation move,
  alias write, ring reuse, GPU landing), the entry for the affected backing is removed or
  re-keyed BEFORE any subsequent serve.
- MUST-FAIL MUTANTS (at least the four the user named, each a concrete mutant of the cache):
  1. `stale_survives_in_place_rewrite`: the invalidation on content-generation move is
     removed; a rewritten table is served from the old entry. MUST fail the obligation.
  2. `stale_survives_ring_reuse`: the give-back/take invalidation is removed; a reused chunk's
     old table is served. MUST fail.
  3. `contents_only_key_when_heap_gen_changed`: the key drops the view-generation tuple; a
     recreated view under unchanged bytes is served stale. MUST fail (this is the killer D1).
  4. `invalidation_misses_one_alias`: invalidation keys on the VA, not the backing identity;
     a write through a second alias does not invalidate. MUST fail (PB-19).
  Plus: `partial_build_served` (S4), `gpu_landed_served` (S7), `check_then_protect_gap`
  (PB-18 order): each MUST fail.
- MACHINE-CHECKABLE NOW (label honestly): the pure cache-key/invalidation logic (the abstract
  map, the serve predicate, the four mutants) is a small, self-contained module amenable to
  the same `cfg(verus)` ghost-twin treatment as `l0_span.rs`, IF it is extracted as a pure
  function over the abstract state. That extraction is a BUILD task, not done here; nothing
  in this note is verified. The obligation is STATED, not proven. Do NOT label any of this L5
  until a Verus/Lean check actually passes on the extracted module with the mutants failing.
- UNKNOWN (U_Lim, not machine-checkable today): the STAMP COVERAGES completeness (every guest
  writer hooked, section 4.3) is an empirical census property, not a proof; the ring-reuse
  coverage has an unhooked third release site (OP-9); the alias-the-watch-does-not-report case
  (MEM-A16 SILENT) is counted, not proven; the CBV-data-at-submit and the residency side
  effects (`readable`) are entangled with the host heap state and are not yet isolated into a
  pure spec. These stay U_Lim and are guarded by fail-closed + the runtime canary, not by a
  theorem. A green check on the pure module would be at most L1-L4 for that module, never a
  verified implementation of the whole hook (memory: verification-levels-and-both-witnesses).

---

## 8. WHAT IT REMOVES AND WHAT IT ADDS (ms against today's baseline; critical path)

### 8.1 Removed (bounded by measurement, NOT per-call times a guess)
- The redundant re-read + re-hash + re-resolve + re-make of UNCHANGED, generation-stable,
  context-stable tables ACROSS lists. The population is `pure_reuse` (M2/M4); the ms is the
  tables-stage share of that population (M1), NOT the contributor's 12-16 us times a guessed
  bind count.
- MEASURED context (run 190231, shop, via SUBMIT-DESCRIPTOR-REFUTE-B:124-127): pool 123.9 ms
  all-thread / 42,337 calls (~15.5 ms/thread, 8 threads); lane 39.3-40.4 ms of a 39.7 ms
  frame; title 0.0 ms room wait. The removable ms is the tables share of the pool AND the
  lane's wait on recordings that the tables share causes. If the pool is not the limiter
  (15.5 ms/thread avg < 39.7 ms frame), removing pool work may move the lane wait little:
  the prize is the LANE delta, measured by the lane-wait split (section 3.2) and Coz/intervene,
  not the pool sum.
- The CPU reads taken off the ring: the descriptor-translation consumer reads (M5). In PC
  memory these are cheap (ZEROCOPY-COMPARE-1:98, rring7: rd.buffer ~0.3 us PC vs ~69 us card,
  ~40k calls/frame, THEIRS for our build); removing them is a small PC-memory CPU saving and
  the precondition for the second-order question below.

### 8.2 Added (cost in ms, not MB)
- The builder hook stub on the title's store path: a few stores + a record per builder call
  (GUESS, same shape as DESC-SITES §7: ~12 instructions + 2 byte stores per record). At the
  builder call rate (M3/M5) this is title-thread time spread over the recording threads; the
  count measures it as count-vs-off prepare delta (go bar (iv) <= +0.5 ms). It could EXCEED
  the win if the builder is called very often (the DESC-SITES lesson: hook cost may exceed
  the prize).
- The bind-time validation: a content-hash re-check + generation re-validation per cached
  bind. This is NOT free; it is the price of correctness (section 6). The cache only pays if
  validation is cheaper than full re-translation. M1/M2 bound it.
- Cache memory: one entry per distinct table generation (key + resolved identities + host
  slot indices). Bounded by the distinct-generation count (M2) times the entry size; the
  count reports resident bytes. The existing `fresh_tables` is per-list; the cross-list cache
  is larger and needs a sweep (the `tabled_keep_sweep` pattern, `descriptor/host.rs:1295`).
- Invalidation cost: on every generation move / ring reuse / alias write. If `dep_viewgen` +
  `dep_context` are high (M4), invalidation fires constantly and eats the prize (go bar (iii)).

### 8.3 The second-order GPU-local question (CONDITIONAL, not claimed)
OP-9 / ZEROCOPY-COMPARE-1:61-62: the ring in CARD memory made frames take 800 ms+ BECAUSE our
CPU reads descriptors out of it (~69 us/read vs ~0.3 us in PC memory, ~40k reads/frame,
THEIRS/reference line). IF descriptor translation were the LAST substantial CONSUMER reader
of the ring, removing those reads could reopen GPU-local placement. This is a DISTINCT
second gain, CONDITIONAL on the remaining-reads census (M5).
- What the census must show: after removing descriptor-translation consumer reads, the ring's
  remaining CONSUMER reads (constants, lists, textures, probes, any other) are negligible in
  count and bytes per frame. Producer reads (refresh/send/compare/land/copy-run) are the
  copy's own production and are exempt under `VICTORY_CENSUS_PRODUCER_EXEMPT`
  (`readcensus.rs:38-44`); they do not block placement the same way. The census splits these.
- DO NOT CLAIM GPU-local becomes viable. M5 decides. If other consumer reads remain
  substantial, GPU-local stays catastrophic and the second-order gain is refuted. PC-memory
  direct-read (the OP-9 route, RING-ROUTE-DESIGN-1) stays the banked comparison; this hook is
  a CPU-side memo on the PC-memory route, not a replacement for it.
- Even if M5 is clean, GPU-local placement is the RING-ROUTE substitution lever (OP-9, G-5
  broken by single-allocation substitution on the reference line, NOT in our build), with its
  own PB-18/PB-14 gates. This hook does not implement it; it only removes one precondition
  (our CPU reads). Label: I_Lim (re-implementation), U_Lim (our payoff unmeasured).

### 8.4 Does removing our CPU ring reads change the PC-vs-card decision?
Not by itself. The PC-memory decision rests on the CPU read cost (cheap in PC, catastrophic
in card). Removing descriptor reads reduces the CPU read population but does not make card
memory fast for the REMAINING reads. The decision changes only if M5 shows the remaining
consumer reads are negligible AND the ring-route substitution is implemented AND its PB-18
epoch gate is satisfied. None of those is established here. Do not overclaim.

---

## 9. MUST-FAIL CONTROLS (at least one per claim; a zero without one proves nothing)

- C1 STALE CACHE (in-place rewrite): translate at write, guest rewrites before bind, bind MUST
  NOT use the stale translation (section 6 must-fail). Mutant 1 (section 7) fails the
  obligation; the runtime canary asserts EXPECTED MATERIAL BYTES, not a valid index
  (zero-copy.md §G wrong-material lesson).
- C2 STALE CACHE (heap generation): unchanged bytes, recreated view; bind MUST re-resolve
  (D1). Mutant 3.
- C3 STALE CACHE (ring reuse): give back and re-take the chunk; the old table MUST NOT be
  served. Mutant 2.
- C4 INVALIDATION MISSES AN ALIAS: write through a second VA; the first VA's cache MUST
  invalidate. Mutant 4.
- C5 BYTE-CHECK REFUSAL: a different guest build (one window byte changed) MUST be refused,
  nothing patched (the DESC-SITES all-or-none rule, `callhook::hook_entry:164` /
  `patch_bytes:297` exact compare). A shape-only `hook_entry_scan` hook MUST NOT be used for
  the builder (section 4.3); the test shows a parseable-but-different prologue is refused by
  the exact window. Positive control: the correct build IS patched and the stub runs.
- C6 COUNTER-LIVE POSITIVE CONTROL: section 3.4 (`counter_live`, `dep_viewgen_live`,
  `dep_context_live`, `census_live`). Each proves its counter is not blind.
- C7 OFF-PATH BYTE-IDENTICAL: with `VICTORY_DESC_TABLE_COUNT` off, the bind path is
  byte-identical to the baseline (the existing off-path test shape; compare the made host
  descriptors and the frame line). A count that changes what is made fails.
- C8 PARTIAL BUILD / PARTIAL BIND: a table built across several stores, bound mid-build, MUST
  NOT be served a partial translation (S4/S5); the completion stamp + whole-span hash refuse.
- C9 GPU LANDING: a table whose backing received a declared GPU landing MUST NOT be served
  from the CPU stamp (PB-13, S7); fail closed to re-read.
- C10 UNHOOKED WRITER: a plain store to a cached table range from a writer the census missed
  MUST force a re-read (CP-A13 "no skip without a stamp"); the cache fails closed. This is
  the DESC-SITES T1 shape.
- C11 CHECK-THEN-PROTECT GAP: an injected write between the stamp validation and the record
  read MUST be caught (PB-18 order); the validation and read are under one lock/order.
- C12 WT-A1 NO BLOCK: the stamp stub MUST NOT block a legal title store (watchdog: a title
  store completes within bound with the hook on).

Each control names the claim it refutes and has a positive counterpart (the correct case
passes). All through `python -I tools/check.py <worktree> --base C`; quote its WORKBOARD line,
never hand-write "passed".

---

## 10. KILL SEQUENCES (smallest fix each; classified H_Lim / I_Lim / U_Lim; PB-13 the only H_Lim)

- K1 THE KILLER (D1/D2): translation depends on view generations and bind context, so a
  contents-only cache is wrong. Sequence: cache keyed on content hash alone; a view is
  recreated under unchanged bytes; the bind serves the old view; wrong material. Smallest
  fix: key on the full tuple (content gen, view gens, reader, epoch) and re-validate at bind
  (section 5/6). Class: I_Lim (our cache key/validation choice; a different implementation
  keys correctly). NOT H_Lim. If the dependence counter (M4) shows the stable population is
  tiny, the lever is refuted ON COST (I_Lim), not declared impossible.
- K2 OFF THE CRITICAL PATH: the pool is parallel and not the limiter; cutting pool CPU moves
  the lane wait little; 0 frame-ms. Sequence: build the hook, pool ms drops, lane wait
  unchanged, frame unchanged. Smallest fix: do not build the live cache; the count (section
  3.2 lane split + Coz/intervene) decides first. Class: I_Lim (scheduling/where the ms is) +
  U_Lim (causal value unmeasured). NOT H_Lim.
- K3 STAMP COVERAGE INCOMPLETE: a guest writer of the table range is not hooked; the stamp is
  blind; a pre-call write is missed (CP-A25/CP-A13). Sequence: cache serves a table whose
  unhooked writer changed it; stale material. Smallest fix: fail closed to the bind-time
  re-read until the census is clean (section 4.3); the cache is opt-in per covered region.
  Class: I_Lim (hook coverage) + U_Lim (the 115-writer census is THEIRS, our coverage
  unmeasured). NOT H_Lim.
- K4 RING REUSE COVERAGE GAP: the third release site is not hooked (OP-9); a reused chunk's
  old table is served. Sequence: give-back through the unhooked site, re-take, bind serves
  stale. Smallest fix: hook the third site or refuse to cache tables in chunks whose reuse
  is not fully observed; fail closed. Class: I_Lim (hook coverage) + U_Lim (reuse timing).
  NOT H_Lim.
- K5 GPU LANDING BLINDNESS: the table backing is GPU-written; the CPU stamp cannot see it.
  Sequence: a landing changes the table; the stamp does not fire; stale serve. Smallest fix:
  refuse to cache GPU-writable/landed backings (PB-13). Class: H_Lim for the underlying fact
  (GPU DMA bypasses the CPU dirty bit, PB-13, MEASURED) but the DESIGN limitation is I_Lim
  (we refuse, so no stale serve); the H_Lim is the reason the refusal exists, not a wall
  against the lever on the GPU-RO ring. Label carefully: PB-13 is H_Lim; the cache's
  fail-closed refusal is I_Lim.
- K6 HOOK COST EXCEEDS PRIZE: the builder is called so often that the stub's title-thread time
  exceeds the lane saving (the DESC-SITES lesson). Sequence: count-vs-off prepare delta >
  saving. Smallest fix: do not build; or stamp only the high-reuse tables (M2). Class: I_Lim
  (cost), U_Lim (unmeasured). NOT H_Lim.
- K7 INVALIDATION STORM: `dep_viewgen`/`dep_context` high; the cache invalidates constantly;
  validation + invalidation cost eats the prize. Sequence: M4 shows frequent dependence
  moves; net saving negative. Smallest fix: do not build the cross-list cache; keep the
  existing within-list memo. Class: I_Lim. NOT H_Lim.
- K8 SECOND-ORDER REFUTED: M5 shows other substantial consumer ring reads remain; GPU-local
  stays catastrophic. Sequence: remove descriptor reads, place ring in card memory, frames
  800 ms+ from the remaining reads. Smallest fix: keep PC memory; do not claim the
  second-order gain. Class: I_Lim (placement) + U_Lim (remaining readers unmeasured). NOT
  H_Lim (the 800 ms is a CPU-read-cost fact on the reference line, THEIRS, not a hardware
  wall against PC-memory direct-read).

No kill sequence declares impossibility. Every DO-NOT-BUILD is a cost/risk verdict (I_Lim) or
an unmeasured question (U_Lim). PB-13 remains the only H_Lim, and it is handled by refusal.

---

## 11. LEDGER CONSISTENCY (co-owned states; the cache is a new region-like object)

The region learning ledger is CO-OWNED between INSTRUCTION-BOOK-DESIGN-1 and
RING-ROUTE-DESIGN-1 (states UNLEARNED / BOOK-LIVE / SHADOW / LEARNED / REGRESSED;
INSTRUCTION-BOOK-DESIGN-1 §0g). Do NOT invent a parallel set. The translate-once cache is a
new region-like object (a cached table range) needing its own invalidation and regression
story consistent with those states:
- The cache entry's backing identity + generation is the SAME region id schema the ledger
  uses (reservation identity + PB-4 generation; INSTRUCTION-BOOK-DESIGN-1 §0g REGION ID
  SCHEMA). A remap invalidates the identity (PB-4), which invalidates the cache entry.
- UNLEARNED: the table range is not stamped; the bind re-reads exactly as today (the cache is
  inert). This is the default and the off-path.
- BOOK-LIVE: the range's writers are hooked (the stamp = the book for tables); the cache may
  serve an unchanged generation, guards/watch stay armed as the backstop, a miss or an
  unhooked write falls back to the bind-time re-read. This is the PRIMARY graduation target
  for the cache (the same shape as the ring's BOOK-LIVE: guards armed, book replaces asking,
  miss falls back). It does NOT remove the bind-time re-read backstop.
- SHADOW: the cache is computed and compared against the bind-time re-read but NOT served
  (check mode); counts agreements/disagreements. This is the count/check arm that proves the
  cache would be correct before it is trusted.
- LEARNED: the cache serves without the bind-time re-read backstop (guard removal analogue).
  This is the further, riskier step, reachable ONLY by runtime graduation after the coverage
  gate (every writer hooked, census clean) AND the cost gate (validation + hook + canary <
  re-read removed), never config-settable (the A-P0-3 rule). For tables, LEARNED is NOT
  proposed by this design; the cache keeps the bind-time validation even when serving (the
  validation IS the correctness property, section 6, so "LEARNED without re-read" would mean
  trusting the stamp alone, which needs the full coverage proof). Default target: BOOK-LIVE.
- REGRESSED: a canary or a dependence move catches a stale serve; the entry is invalidated,
  the range falls back to UNLEARNED/BOOK-LIVE re-read, and the already-happened stale serve
  is journaled/counted (the A-P0-2 rule: recovery journals the write that already happened,
  not just future ones). One stale submission is COUNTED, a SILENT title-visible deviation
  needing sign-off if it ever ships.
- Graduation granularity (co-owned, §0g): the cache serves per TABLE RANGE whose writers are
  covered, not per whole ring. The ring-route's LIVE-SERVE substitution unit is the whole
  registered buffer (a ring-only placement cannot serve it); the cache is a CPU memo and is
  finer (per table range), like BOOK-LIVE's booked-chunk unit. Do not conflate the cache's
  per-range serving with the ring-route's per-buffer live-serve.

---

## 12. THE IN-GAME JUDGEMENT PLAN (for MAX; agents never launch or wait on a run)

- ONE merged exe, fresh byte copy per run, own name. All new switches DEFAULT OFF; the first
  A/B phase is all-new-off (byte-identical baseline). The count stage is the only thing built
  first; no live cache, no builder hook in the judgement exe until the count answers.
- Spot: the canonical SHOP front (-2029.14, -5326.99, 5.98, 0), noon, 256 lists, save
  data-9376 (memory: measurement-spot-shop-front; NOT the road spot). Matched draws (ab.py
  fit), gameplay camera held, teleport each phase. The shop is the fps bar; a road/load/
  cutscene scene is a SEPARATE later check (the shop verdict says nothing about the road,
  the DESC-SITES reopen condition).
- Count arm: `VICTORY_DESC_TABLE_COUNT=1` + `VICTORY_READ_CENSUS=1` + `VICTORY_READER_CLASS=1`
  (+ `VICTORY_CENSUS_PRODUCER_EXEMPT` per the placement question) + `VICTORY_COZ` on the
  table/descriptor region. Run in BOTH arms so the count overhead is paired. The arm carries
  the substrate as the launcher sets it (THIN=1, relay default 2 => the behind lane is live;
  do NOT set VICTORY_RELAY=1, which would downgrade relay, the SUBMIT-DESCRIPTOR P0 lesson).
- Which counters answer it (the run script greps the first 60 s for each expected line and
  STOP-RUNs/voids if one is missing; a count that prints nothing is UNKNOWN, never 0):
  - M1: the prep-split "tables" stage line (`prepsplit.rs:665`) and "descriptor copies per
    frame: table fills ... ms" (`perf.rs:1817`); per-thread pool max/mean.
  - M2/M3/M4: the new generation-ratio and dependence line (pure_reuse, dep_viewgen,
    dep_context, dep_epoch, dep_cbv, distinct generations, total binds, post-construction
    changes).
  - M5: the read-census consumer/producer frame line, filtered to the ring reservation.
  - Lane: the lane wall ms CPU vs driver-blocked, its wait on recordings; the title's room/
    present waits (already printed).
  - Coz: the causal frame-ms delta for the table region (inconclusive if card-bound; the
    lane split + intervene A/B decide).
- Decision (MAX reads, agents do not): apply section 3.5. If the killer counter (M4) refutes
  the stable population, or the lane wait does not move, or coverage is incomplete: DO NOT
  BUILD the live cache (I_Lim/U_Lim), record the verdict. If the go bars hold: design the
  live cache stage (BOOK-LIVE target, section 11), independent refute, then build in
  one-commit stages behind `VICTORY_DESC_TABLE_CACHE` (default off), with the section 9
  controls, then a SECOND shop A/B (cache off vs on, matched draws) plus the expected-material
  -byte canary. The second-order GPU-local question is NOT judged by this run; it needs M5
  clean AND the ring-route substitution implemented AND its own PB-18/PB-14 judgement.
- Locks/runs (CLAUDE.md): before the measured run `tools\lock wait-idle --gate 20 --owner
  MAX`; GAME-LOCK while it runs; recorder ON; end as soon as the question is answered
  (STOP-RUN). Builds through `tools\lock run`. Tests via `python -I tools/check.py`. Ledger:
  `ledger.py seen` before queueing; ingest-run + a verdict row after. Two tracks kept
  separate: this is PERFORMANCE; the PB-18 correctness work is its own launch, not credited ms.

---

## 13. WHAT REMAINS UNKNOWN (U_Lim, named; nothing declared impossible)

- U1 The per-frame TOTAL of table binds and the tables-only ms share (M1): the contributor's
  12-16 us/bind is THEIRS/unverified; our pool average over all kinds is ~2.9 us/call (run
  190231), the tables share is unmeasured. The count gives it.
- U2 The generation ratio (M2) and the dependence-stable population (M4): whether the
  redundancy is content+generation+context stable enough to cache. The killer counter decides
  if the lever exists. Unmeasured.
- U3 The lane's wait on recordings attributable to table translation, and its causal frame-ms
  (section 3.2): the prize is on the lane, but how much of the lane wait is table translation
  is unmeasured. Coz may be inconclusive (card-bound); an intervene A/B is needed.
- U4 The builder identity and stamp coverage (section 4): the table builder is not a single
  verified RVA; the 115-writer census is THEIRS; our coverage (incl. the third ring release
  site, OP-9) is unmeasured. CP-A13's "no skip without a stamp" cannot be kept until clean.
- U5 The remaining CPU ring readers (M5): whether descriptor translation is the LAST
  substantial consumer reader. Decides the second-order GPU-local question. Unmeasured.
- U6 The hook + validation + invalidation cost vs the prize (section 8.2): GUESS until the
  count-vs-off delta and the dependence-move rate are measured. Could exceed the win.
- U7 The L5 refinement obligation is STATED, not proven (section 7): the pure cache module is
  machine-checkable in principle (the `l0_span.rs` shape) but not extracted or verified here;
  the coverage/alias/reuse properties are empirical, not theorems. Nothing is L5.
- U8 Whether the cross-list cache beats the existing within-list memo enough to justify its
  invalidation complexity: the memo already cuts within-list redundancy; the cross-list
  residual is unmeasured.

---

## 14. HANDBACK

- Design path: `W\DESC-TABLE-HOOK-DESIGN-1.md` (this file). Documents only; no code, build,
  run, push, subagent, or worktree edit.
- Contract map summary (section 2): CP-A25/CP-A13 (the stamp is the host rule stricter than
  the kit; no skip without a complete stamp), CP-A2 (read moment SILENT, the early-read
  hazard), PB-18 (the generation-validation invariant is the write-time analogue of "no
  unprotected gap"), PB-4/PB-19 (key on generation + backing identity, not VA/content alone),
  PB-13 (the only H_Lim; refuse GPU-landed backings), GX-A10/A31 (ring reuse invalidation,
  silent half counted), GX-A30 (no cross-list bound-state carry), WT-A1 (lock-free stub),
  MEM-A16/AL-1/3 (alias invalidation). Every row has a must-fail test.
- Stage-1 counter spec + justification number (section 3): five measurements (M1 total
  bind.tables ms/frame via the existing prep-split tables lap + perf table-fills line; M2
  generation ratio; M3 post-construction modification; M4 the killer dependence counter;
  M5 remaining CPU ring reads via READ_CENSUS/READER_CLASS), plus the lane-wait split and Coz.
  Switch `VICTORY_DESC_TABLE_COUNT` default off byte-identical; positive controls
  counter_live/dep_viewgen_live/dep_context_live/census_live. Go bar: pure_reuse share >= 0.5
  AND tables ms material on the pool AND the lane wait moves (or causal delta >= ~1.2 ms
  noise floor) AND invalidation rare AND count overhead <= +0.5 ms. The killer counter is
  decided FIRST.
- Builder identification status (section 4): PARTIALLY identified (DESC-SITES 9 byte-verified
  heap store/copier windows + ringhook per-pass writer +0x325b4f0); NOT a single verified RVA;
  HEAP_HOOKS (340 places) is NOT in this baseline (it is in build-up4526 / the wt reference,
  THEIRS). The census that would find the builder is specified (read-to-writer correlation via
  the fault book + write_sites); no RVA guessed. The builder hook must use EXACT byte windows
  (hook_entry/patch_bytes), NOT shape-only hook_entry_scan.
- Stale-cache enumeration (section 5.2): S1 in-place rewrite, S2 view/heap generation change,
  S3 alias/second view, S4 incremental build, S5 partial bind, S6 ring reuse, S7 GPU landing
  (PB-13), S8 epoch/context move, S9 CBV data change. Each with detection or fail-closed refusal.
- Must-fail controls (section 9): C1-C12, including stale cache (rewrite/generation/reuse/
  alias), byte-check refusal, counter-live positive, off-path byte-identical, partial build,
  GPU landing, unhooked writer, check-then-protect gap, WT-A1 no-block.
- Kill sequences (section 10): K1-K8, each with the smallest fix, classified I_Lim/U_Lim
  (PB-13 the only H_Lim, handled by refusal). No impossibility declared.
- L5 refinement obligation (section 7): architectural spec over unbounded integers, abstraction
  function from the concrete cache, universally quantified serve obligation, four named
  must-fail mutants (in-place rewrite, ring reuse, contents-only key under heap-gen change,
  missed alias) plus partial/landing/check-then-protect. Machine-checkable: the pure cache
  module (l0_span.rs shape), NOT extracted or verified here; UNKNOWN: coverage/alias/reuse
  (empirical). Nothing labelled L5.
- Ledger (section 11): the cache is a new region-like object on the CO-OWNED states
  (UNLEARNED/BOOK-LIVE/SHADOW/LEARNED/REGRESSED), same region-id schema, BOOK-LIVE the primary
  target, LEARNED not proposed, REGRESSED journals the already-happened stale serve.
- Second-order GPU-local (section 8.3): CONDITIONAL on M5 showing descriptor translation is
  the last substantial consumer ring reader; NOT claimed; PC-memory direct-read stays the
  banked comparison.
- Recommendation: BUILD THE COUNT ONLY. The killer (D1/D2 bind-context and heap-generation
  dependence) is REAL from code; the naive contents-only translate-once is INVALID; the
  surviving lever is a stamp + full-tuple validated cross-list cache, and its prize is on the
  LANE (critical path), bounded by measurement, not the contributor's illustrative 12-16 ms.
- What remains UNKNOWN: U1-U8 (section 13).
- Next per CONDUCTOR: MAX launches two independent refutes (lens a contract/data-loss, lens b
  cost/evidence/can-fail), told neither the author's hope nor each other's work; answer every
  P0/P1 in this text with a named failing test; then build stage 1 (count) only, review the
  diff independently, MAX reads it, then ONE merged exe + ONE shop count run. No live cache,
  no builder hook, no GPU-local claim before the count and its refutes.
