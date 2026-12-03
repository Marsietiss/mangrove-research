# SUBMIT-DESCRIPTOR-DESIGN-1: porting the un-banked submit/descriptor CPU levers

Design only (no code, build, run, exe, push). Author: design sub-agent, 2026-12-02.
Tree mapped: `build-ringbook`, head `71b06a266` (branch `max/ringbook`). Every `file:line`
below was read in that worktree, not taken from a graph snapshot (the snapshot in
`docs/anchors/CODEBASE_MAP.md` is of another worktree and its lines differ).

Sources, in the order used (CLAUDE.md holy-grail rule):
- graphify-notes (topic query: submit/descriptor levers). Broad; it surfaced the prior
  desk findings (DESC-SITES, SETTLE-10MS, the pool refutes) that bound this design.
- graphify-code: not used for line numbers. The code graph snapshot is of the release/batch11
  line, not `build-ringbook`; lines were verified by reading the worktree instead. Said per
  source as the rule asks.
- The kit contract set, version 10.0.26100.9661, through our own contract files
  (`docs/contracts/CP.md`, `GX.md`, `LD.md`, `MEM.md`, `WT.md`, and the repo
  `docs/contracts/zero-copy.md` PB rules). Own words, rule ids, no kit text reproduced.
  The frozen PB-18 text used here is the public `build-zc-public/docs/contracts/zero-copy.md`
  (PB-1..22, told-done window, event ladder). The copy inside `build-ringbook` is STALE
  (it still carries the old "IMPOSSIBILITY" wording and a PB-1..24 title); do not cite it.
- Exa: not used. The brief is an internal port map against our own tree and the donor
  reference package; the driver/D3D12 facts needed are already in the contract files and
  the offline spec mirror. Said per source.
- Donor reference (IDEAS-ONLY, never copied/merged): the external research package under
  `ref/victoryhope-20261202/...`, files `04/descriptor-and-submit-summary.md`,
  `05/03-Submit-DrawCalls-Descriptors-and-Shaders.md`, `03/port-blueprints-batch2-d3d12-stalls.md`,
  `03/port-blueprints-batch3-cpu-mandy.md`. All donor numbers are THEIRS (their rig, their
  config), labelled estimate where carried over. No donor handle, code or credit in this note.
- Our own measurements: `VICTORYHOPE-LEVERS-1.md`, `DIAGRAM-TASKZERO-1.md`, the WORKBOARD tail
  (DESC-SITES-REFUTE-B, SETTLE-10MS-1, SETTLE-WAIT-REFUTE-A/B, the count launch 190231,
  the pool refutes A/B), `tools-ab/exp-countlaunch-shop.json`, `release_defaults.rs`.

Statement labels (CONDUCTOR step 2): KIT = console guarantee from the contract set;
MEASURED = our run/canary; CODE = read in the tree; THEIRS = donor, unverified here;
GUESS = host rule with no axiom; ESTIMATE = our projected number, not measured.
Limitation labels (HARD rule): H_Lim proven hardware/architecture; I_Lim implementation
(our code/API/scheduling, a different implementation could do it at a cost); U_Lim
understanding (not yet known). Default I_Lim/U_Lim. Nothing here is declared impossible.

---

## 0. The config and the prize (what "CPU submit-bound" means here)

MEASURED (brief + DIAGRAM-TASKZERO-1): our rig (16-core desktop CPU, 5080-class card,
small-console S profile, 720p internal -> 1080 output) is CPU submit-bound. OFF arm
~42.4 ms matched frame, preparing ~24 ms (copies ~10.9 ms, non-copy ~13 ms), GPU ~10.4 ms.
The memory/zero-copy direction is a DONE-WIN (lowprivate / L0 / ask_flush banked; both pool
refutes and the user diagram agree the residual is small). So the next fps lever is the
submit/descriptor CPU side, not more memory work.

Two cautions that shape every estimate below:

1. The count-launch arm (`exp-countlaunch-shop.json`, run 190231) is the ALL-ON substrate
   arm (UNIFIED_BACK=0, L0, GPU_RO_LEAVES, ASK_FLUSH, WC_BAR=3, CARD_STEPS=2, THIN via the
   launcher), flip 40.70 / A0 ~40.5 ms. It is NOT the OFF 42.4 arm. Numbers from it bound
   the all-on config; the OFF prepare 24 ms is the brief's frame. Do not mix the two.

2. MEASURED (DESC-SITES-REFUTE-B, run 190231): the descriptor heap-sync is ~4.0 ms/frame
   on the ASIDE thread (ask 1.73, read 0.63, make 1.52); the SUBMIT thread waits only
   ~0.63 ms for it. The old "13 ms / 470k" descriptor figure is pre-aside and STALE. Any
   lever whose prize is "descriptor CPU" must be bounded by the submit-thread wait and the
   list-thread bottleneck, NOT by the aside-thread total and NOT by the donor's translating
   CPU. This is the same double-count the pool refutes caught; it is avoided here by naming
   which thread each millisecond is on.

A separate, larger OUR-config lever exists outside this brief's list: the ~10 ms/frame
settle wait (one `relay_wait(WHY_READ)` in `wait_for_other_writers`, UB=0 only) found in
SETTLE-10MS-1 and already being counted (SETTLE_COUNT). It is NOT credited to any lever
here. It is mentioned so the integrator does not mis-attribute its prize to this port.

---

## 1. Ranking: which lever first, by OUR payoff vs risk

The brief lists the donor levers in donor-payoff order. Re-ranked for OUR config after
reading the tree. The decisive finding: several donor mechanisms ALREADY EXIST in our tree
under other switch names, some default ON. Porting them again would double-count. Each
row says what is banked, what is genuinely un-banked, and the honest ceiling.

| # | Lever (donor name) | Status in our tree (CODE) | OUR ceiling / prize | Risk class | Verdict |
|---|---|---|---|---|---|
| 1 | BUFFERS_AT=2 + TABLE_RECORDS=1 (pack per-draw buffer views behind one root SRV; emit only stage-read descriptors) | Mechanism partly present: root views already emitted (`victory-shader/src/emit/host.rs:196-214`), per-list fresh-table memo with AddressHash (`draw.rs:814-816`), `table_same` ON in release (`release_defaults.rs:83`). The PACK route (one root SRV over an upload buffer of packed views, bypassing the 64-dword root cap) and the PRUNE (emit only what a stage reads) are NOT built. | THEIRS: fresh tables 9,294->3,104/frame, translating CPU 227->195 ms. OURS: prize = submit-thread table-wait + list-thread relief, UNMEASURED. ESTIMATE 0-4 ms of the ~13 ms non-copy prepare, bounded by the count. | I_Lim (shader+descriptor implementation), U_Lim (our payoff unmeasured) | COUNT FIRST, then the biggest candidate. Top of the list because it attacks the non-copy prepare directly and is genuinely un-banked in the pack/prune form. |
| 2 | MAP_CHEAP (+ MAP_RUNS + UNMAP_LATER=keep) | Core ALREADY ON: `VICTORY_PAGE_MAP_COALESCE` default on (`xmem.rs:1925-1928`), run-based mapping + exact-match in-place reuse (`map_alias_coalesced`/`view_matches`, `xmem.rs:1931-1983`). This IS MAP_RUNS + UNMAP_LATER=keep. Un-banked residual: background eviction off the mapping job, and trimming PHYSICAL lock queries (we have `let_the_waiters_in`, `xmem.rs:1990`, a yield, not a trim). | THEIRS: mapping job -1.94 ms, submit thread -1.28 ms, ~98% remapped in place. OURS: in-place reuse already on; residual prize = eviction/lock ms on the submit thread, UNMEASURED. ESTIMATE 0-1.3 ms. | I_Lim; eviction touches WT-A1/A3, MEM-A23 (live-page hazard) | COUNT the mapping-job ms first; build only the residual (eviction thread + query trim), not the coalesce again. Cheap, no shader change. |
| 3 | HEAP_ROUNDS_COVER (accept any heap-sync round started after title handoff) | Mechanism ALREADY EXISTS: `VICTORY_HEAP_TICKET` (`descriptor.rs:365`), `ROUND_COVERS`/`Covers` wait (`descriptor.rs:267,317-336,439-449`), `preparing_put_at`/`PUT_AT` (`descriptor.rs:385-396`). OFF in the measured arm (not set). GATED: it pays only with the behind lane (`queue/behind.rs:1044`), which needs `started()` = relay + cuts (`behind.rs:1057-1063`). Relay is OFF in the arm. | THEIRS: rounds 34->8/frame, line wait 1.66->0.59 ms. OURS: MEASURED submit heap-round wait ~0.63 ms (DESC-SITES). Ceiling ~0.6 ms, and only if the relay/async substrate is on. | I_Lim (enable existing + substrate dependency), U_Lim (residual gap) | NOT a new port. Verify/enable the existing `VICTORY_HEAP_TICKET` with the substrate in the A/B arm; count TICKETS. Small, gated. Do not claim the donor 1.07 ms. |
| 4 | KNOWN_ALL + LIST_KEEPS + ROOT_KEPT (per-stage precompute, memo/pool/root hash caches, keep tables across epochs, retain dynamic-slot refs to reset) | Partly banked: `table_same` ON, `fresh_tables` AddressHash memo (`draw.rs:816`), `tabled_keep`/`tabled_keep_sweep` (`descriptor/host.rs:1283-1313`), `DynamicBits`/`kept[]` (`descriptor/host.rs:118,306`). Un-banked residual: per-stage metadata precompute, keeping known tables valid ACROSS epochs, retaining refs to list reset/completion. | THEIRS: bundled with the table cuts. OURS: incremental over `table_same`. ESTIMATE 0-1 ms after count. | I_Lim; descriptor identity/generation (PB-4, PB-19), stale-record hazard (the CC1/CC2 black-faces case, `descriptor.rs:357-363`) | Incremental, after the count and after lever 1. Highest staleness risk of the set; needs the material-byte canary. |
| 5 | READ_AHEAD (background pre-refresh of host shadows for queued submissions) | `host/ahead.rs` ABSENT (only `texture/ahead.rs` exists). `Batch::refresh_front`/`refresh_ahead` exist (`host.rs:14860,15609,12081`). A background pre-refresh thread for already-translated queued submissions is NOT built. | THEIRS: in flight on a donor worktree, no number given. OURS: UNMEASURED; overlaps THIN/aside/refresh_front. | U_Lim; PB-18 epoch (reading title bytes after handoff), CP-A25 | COUNT FIRST (does the submit thread wait on refresh of queued submissions?). Lower priority; the settle-wait lane already covers the biggest wait. |
| 6 | FETCH_ON_CARD (GPU copies flagged readback pieces inside the flight's own submission) | Overlaps `relay_copy` (`VICTORY_RELAY_COPY`, `host.rs:4201-4221`, default 0), `relay_exact` (RELAY=2), `make_relay_fetch` (`host.rs:4558`), `card_steps` (CARD_STEPS=2 in the arm). Relay is OFF in the arm; whether readback fetch is already in-submission under CARD_STEPS=2 must be counted. | THEIRS: readback wait 13-40 -> 3-5 ms (carry-ring). OURS: UNMEASURED; the related ~10 ms settle wait is the SETTLE lane, not credited here. | U_Lim; PB-18, LD-A2/A3 (write-back before told-done) | COUNT FIRST. Do not build until the readback-fetch path and its wait are measured under the arm's CARD_STEPS=2. |
| 7 | S-profile render-target reserve 3072 -> 1792 MB | ALREADY BANKED AND EXCEEDED: exe default 3072 (`resource.rs:1858`), but the S-profile launcher sets `VICTORY_CARD_ROOM_FOR_TARGETS_MB=1536` (`release_defaults.rs:225`). We are at 1536, below the donor's 1792 target. | THEIRS: kills "no room" refusals, on-beat 55.9->62.7%. OURS: 0 ms from this lever as stated (already lower). Residual = whether 1536 itself causes no-room refusals (`draw.rs:3604,3619`), a count, not a port. | CODE/MEASURED | NOT a port. Do not lower below 1536 without the no-room count; lowering risks target refusals (the reserve is room kept FOR targets). |

Ranking summary: the only genuinely un-banked, potentially large lever for OUR config is
#1 (descriptor pack/prune), and its prize is UNMEASURED here (the donor 32 ms translating
CPU is on a weaker CPU with 8 threads and ~26,800 fresh tables/frame; ours is a 16-core
CPU with THIN parallel translation and `table_same` already on). #2 is a cheap residual
(the core is on). #3 is an enable-existing with a ~0.6 ms measured ceiling and a substrate
gate. #4-#6 are count-first incrementals. #7 is done. Therefore: COUNT FIRST for #1, #2,
#5, #6; the build order in section 4 follows the count, not the donor's headline numbers.

---

## 2. The top three levers: mechanism in OUR code, contract map, refusals, switches

### 2.1 Lever 1: descriptor pack + prune (BUFFERS_AT=2 / TABLE_RECORDS=1 equivalents)

Donor idea (THEIRS, ideas-only): pack per-draw shader-resource buffer views into per-draw
upload memory behind a SINGLE root SRV (so the 64-dword root-signature cap is not hit by
N root SRVs), and emit only the descriptors a stage actually reads. Re-implemented here,
not copied.

OUR hook points (CODE, verified in build-ringbook):
- Root signature today: `victory-shader/src/emit/host.rs:174 root_signature_for`. Per-stage
  user data is root constants (`:178-186`, `Num32BitValues = s.user_data_dwords().max(1)`);
  root views follow as `D3D12_ROOT_PARAMETER_TYPE_SRV/UAV/CBV` (`:196-214`), versioned desc
  1_1 (`:253-256`). The 64-dword cap is the D3D12 root-signature limit (KIT: PC API page
  shipped in the contract set; the console inherits it). The pack route replaces many root
  SRV parameters with ONE root SRV whose buffer holds packed view records the shader indexes.
- Per-draw table making and the fresh-table memo: `draw.rs:814-816`
  `fresh_tables: HashMap<(u64 table, u32 slot count, u64 contents hash), FreshTable, AddressHash>`;
  `draw.rs:959 tables_done` / `:970,1603-1617` clear it per list; `draw.rs:4934-4938`
  `table_same` SameEntry key (skipped for UAV kind). `perf.rs:840-849,1078` `table_same`
  (VICTORY_TABLE_SAME, release default 1); `perf.rs:1798-1824` prints entries / not-made-afresh.
- Buffer views made ready for index-picked shaders: `draw.rs:1405 heap_buffer_pass` (CP-A13
  row: every buffer view of a heap refreshed once per list). This is the population the
  pack route would move into an upload buffer behind one root SRV.
- Descriptor record identity: `descriptor/host.rs:278` record = (view index, generation);
  `:703-705` handle = `[tag, i, generation]`, `VIEW_TAG`; `descriptor.rs` mirror path.
- Descriptor timing counters already present: `draw.rs:1255` "ms from the table, ms by slot";
  `perf.rs` TABLE_SAME_COUNTS. The submit-thread table-wait (donor "bind.tables blocking ms")
  is the counter to ADD in the count stage (hook at the bind/table-done wait, `draw.rs`
  bind path near `:4934` and `list.rs tables_done`).

Mechanism (re-implementation, behind switches):
- PRUNE (TABLE_RECORDS equivalent): when making a table for a bind, emit only the slots a
  stage reads (the shader's resource tracer already knows reads: `victory-shader/src/resource.rs`
  Tracer/track). Skip unread slots instead of emitting the full declared range. This cuts
  fresh-table slot count and the per-slot make cost. Default off = emit all, byte-identical.
- PACK (BUFFERS_AT=2 equivalent): for per-draw buffer SRVs that would exceed the root cap,
  write packed view records into a per-draw upload-arena block (CP-A11/A12 upload memory,
  `upload.rs` arenas) and bind ONE root SRV over it; the shader reads views from that buffer
  by computed index instead of N root SRVs. Requires a shader-emit change (the descriptor
  resolve path reads the packed buffer). Default off = the existing root-view/table path.

Contract map (rule -> what the design does -> kept/SILENT/broken + test):
- CP-A13 (descriptor records are WC, read at submit; may not skip re-reading a slot without
  a stamp): PRUNE skips UNREAD slots, not re-reading. A slot a stage reads is still made and
  stamped. KEPT, provided "reads" is the shader's actual read set, not a guess. Test:
  a stage that reads slot k gets k's current record; a slot no stage reads is not emitted.
- CP-A25 / CP-A2 (writes before the submit call must be seen; read moment SILENT up to
  execution while no done signal): the packed upload block is written at prepare, before
  send; the shader reads it at execution. The block is flight-private (CP-A12 lifetime).
  KEPT if the block is frozen before the submit call returns and held to the consuming
  fence (PB-18 route (a) snapshot). A packed block refreshed while a flight reads it =
  PB-18 violation. Test: must-fail below.
- PB-19 (overlap identity: descriptor/table and buffer views sharing backing use one
  backing identity + generation, exact inner offsets): packed views must carry the same
  (section, generation, page offset) identity as the table path; two VAs over one page
  resolve to one home. KEPT by reusing the existing record identity (`descriptor/host.rs:278,703`).
  Test: an aliased buffer view packed at two offsets resolves the same bytes.
- PB-4 (generation changes on destroy/recreate/unmap/remap/page replacement; stale lookups
  invalidated): a packed view record must be invalidated when its backing generation moves.
  The pack cache keys on generation, not just address. KEPT. Test: remap the source page,
  the packed record is rebuilt, not served stale.
- GX-A30 (per-resource state carries across lists; a list starts with no bound state):
  the packed root SRV is bound per list; no cross-list carry. KEPT.
- CP-A11/A12 (upload memory write-once/read-once, valid GPU address, lifetime of the list):
  the packed block lives in the upload arena, held until the list's flights land (CP-A5).
  KEPT. Test: reset the list right after Execute while a flight reads the block; the block
  survives to landing.
- Root-signature cap (KIT, D3D12 64 dwords): PACK exists to stay under it. The design must
  FAIL CLOSED if the packed root parameter set still exceeds the cap (fall back to tables),
  never emit an invalid root signature. Test: a bind whose root constants + one SRV exceed
  64 dwords is refused to the table path, counted.
- SILENT: whether the title rewrites a descriptor slot after Execute (CP open question 8).
  The pack path does not change this; it is counted, not assumed. Changing title-visible
  behaviour there needs sign-off.

Fail-closed refusals (default off = byte-identical old path):
- Shader does not support the packed-resolve path (no tracer read set, or a stage whose
  reads cannot be proven) -> emit the full table, count the refusal.
- Packed root parameter set would exceed the cap -> table path.
- Backing generation unknown / aliased / unresolved -> table path (PB-11 fail-closed).
- Upload arena cannot serve the block (no room) -> table path (the existing no-room refusal,
  `draw.rs:3604`), never a partial pack.
- Any refusal is counted by kind; a zero without a positive control proves nothing.

Switches (ours, re-implemented, default off):
- `VICTORY_DESC_COUNT=1`: count only. Fresh tables/frame, slots emitted vs read, submit-thread
  table-wait ms, pack-eligible binds, refusals by kind. No behaviour change.
- `VICTORY_TABLE_RECORDS=1`: PRUNE live (emit only stage-read slots). 0 = emit all (old path).
- `VICTORY_BUFFERS_AT=2`: PACK live (one root SRV over packed upload views). 0 = old root/table
  path. (Value 2 matches the donor's mode number; 1 reserved, not used.)
- Both live switches require the shader-emit support compiled in; without it they refuse to
  the old path and log once. Off = byte-identical.

### 2.2 Lever 2: MAP_CHEAP residual (background eviction + PHYSICAL query trim)

Donor idea (THEIRS): run-based mapping + in-place page retention + background eviction +
trimmed PHYSICAL lock queries in CopyPageMappings. The first two are ALREADY OURS and ON.

OUR hook points (CODE):
- `xmem.rs:1925-1928 page_map_coalesce()` = `VICTORY_PAGE_MAP_COALESCE != "0"`, DEFAULT ON.
- `xmem.rs:1937 map_alias_coalesced`: walks contiguous source/destination runs (`:1964-1981`),
  and `:1974 if !view_matches(...) { unmap; map }` = in-place retention (an exact-match view
  is reused, not remapped). This is MAP_RUNS + UNMAP_LATER=keep, already implemented.
- `xmem.rs:1931 view_matches`: same size, same section Arc, same index = reuse.
- `xmem.rs:969 PHYSICAL` mutex, `:974 PHYSICAL_WAITERS`, `:977 physical()` (counts waiters),
  `:1990 let_the_waiters_in` (yields up to 5 ms to a title mapping call waiting on PHYSICAL
  between batch ranges). This is a fairness yield, NOT a query trim.
- `queue.rs:1306-1326 copy_page_mappings` (CopyPageMappingsBatchX entry), `xmem.rs:2002 map_alias`
  (pool census hook), `xmem.rs:1050 XMemAllocatePhysicalPages`, `:1149 XMemFreePhysicalPages`.
- Eviction today: `inplace.rs` gone/title_memory_freeing, `descriptor/host.rs:1295 tabled_keep_sweep`
  (frame-grace sweep). Whether past-bound page eviction runs on the mapping job or aside
  must be confirmed at build (the donor moves it to a background thread).

Mechanism (residual only, behind a switch):
- Move past-bound kept-page eviction off the mapping job onto a background thread (the
  existing aside/sweep infrastructure, `host/aside.rs`, `host/sweepfirst.rs`), so the
  submit/mapping thread does not pay eviction ms.
- Trim redundant PHYSICAL lock takes in the batch path: take PHYSICAL once per coalesced
  run rather than per page, and skip the query when `view_matches` already proves reuse.
  (The coalesce path partly does this; the residual is the per-range re-take and the
  `let_the_waiters_in` yield cost.)

Contract map:
- MEM-A14 (MapPhysicalPages over a mapped range replaces the old mapping; NULL unmaps; the
  reservation stays): eviction must unmap only past-bound pages, never the reservation.
  KEPT. Test: evict a kept page, the reservation survives, a later map succeeds.
- MEM-A16 / AL-1/AL-3 (one page shown at many addresses, all show the same bytes): in-place
  reuse (`view_matches`) must not break cross-alias coherence. KEPT (the existing guard).
  Test: two VAs over one page, evict through one, the other still resolves the same bytes.
- MEM-A23 (the title must keep pool pages mapped while copied mappings are in use; the copy
  holds no reference): background eviction must NOT free a source page a copied mapping
  still uses. This is the live-page hazard. KEPT only if eviction is fence-gated (the
  consuming flight landed) AND the page is past-bound. Test: must-fail below.
- MEM-A24 (no-hazard flag = the title promises no work in flight uses the old mapping; our
  reading, not the page's words): eviction that relies on no-hazard must count it, not assume
  it. SILENT/host reading, counted.
- WT-A1 (GUARANTEE: a title thread may write committed writable memory at any moment, no
  fault, no wait for GPU): eviction must NEVER unmap/decommit committed writable title
  memory the title may still write. Doing so turns a legal title store into an AV (WT-A3).
  This is the hardest guard. KEPT only if eviction targets host kept copies / past-bound
  pool pages, never live committed title reservations. Test: must-fail below.
- WT-A3 (LIMIT: a write to never-committed/decommitted/released/unmapped memory raises an
  AV in the title): the failure mode if eviction is wrong. The guard is WT-A1's.
- PB-7 (home alive until last referencing resource/segment/fence/landing retires; GPU fence
  and CPU landing are separate edges): eviction waits for BOTH edges. KEPT.
- PB-9 (mapping changes serialized; lock order acyclic): the background eviction thread must
  take PHYSICAL/VIEWS in the proven order (no VIEWS->GUARDS while GUARDS->VIEWS). KEPT by
  reusing the existing lock order; a new thread must not invert it. Test: deadlock control.
- CP-A21 / MEM-A22 (page-mapping destination: CPU tables not modified): the trim must not
  start asking the write watch for a mapping destination. KEPT (the existing path).

Fail-closed refusals:
- Page not provably past-bound, or a copied mapping still references it, or the consuming
  flight has not landed (both edges) -> do not evict, count.
- Page is committed writable title memory (WT-A1) -> never evict, count.
- Alias count over the bound / unresolved -> fall back to the per-page path (PB-11).
- Lock order would invert -> refuse the background take, do it inline (old path).
- Default off = the existing coalesce + inline eviction, byte-identical.

Switches:
- `VICTORY_MAP_COUNT=1`: count only. Mapping-job ms on the submit thread, PHYSICAL takes
  and waiter-ms per batch, in-place reuse rate (view_matches hits), eviction ms and where
  it runs. No behaviour change.
- `VICTORY_MAP_CHEAP=1`: residual live (background eviction + PHYSICAL trim). 0 = old path.
  Requires `VICTORY_PAGE_MAP_COALESCE` on (it is, by default); if coalesce is off, MAP_CHEAP
  refuses (the residual assumes runs). Off = byte-identical.
- Do NOT add a new MAP_RUNS/UNMAP_LATER switch: that mechanism is `VICTORY_PAGE_MAP_COALESCE`,
  already on. Re-implementing it would double-count.

### 2.3 Lever 3: HEAP_ROUNDS_COVER (enable the existing heap-ticket, count the residual)

Donor idea (THEIRS): let a submission accept any heap-sync round started after the title
handoff, cutting rounds and the line wait. OUR tree already implements the safe form.

OUR hook points (CODE):
- `descriptor.rs:365 heap_ticket()` = `sync_aside() && opted!("VICTORY_HEAP_TICKET")`.
  `sync_aside()` (`:215`) defaults ON (`VICTORY_HEAP_SYNC_ASIDE != "0"`). `VICTORY_HEAP_TICKET`
  is opt-in, OFF in the measured arm.
- `descriptor.rs:244 begin_sync_heaps`: with heap_ticket, `:320 PUT_AT` (when the title put
  this submission in the behind lane) or `:321 LAST_ENQUEUED` (latest submit call);
  `:322 if ROUND_COVERS > enqueued` -> `TICKETS[0]` (round already over, no wait);
  `:327 else TICKETS[1]` + `Wait::Covers(enqueued)` (`:439-449` waits for a round begun after
  enqueued). Without heap_ticket: `:331-336` asks a fresh round and waits `Wait::Round(mine)`.
- `descriptor.rs:371 title_submitted` (called at Execute, `queue.rs:586`): bumps LAST_ENQUEUED,
  asks a round if none pending.
- `descriptor.rs:394 preparing_put_at` (the behind lane says when the title enqueued).
- `descriptor.rs:753` prints TICKETS[0]/[1] per frame (the count line).
- The SAFETY guard (CODE, `descriptor.rs:357-363` comment): a round stands for a submission
  only if it reads the heaps AS THEY ARE when it begins; its take of what was written
  (`sync_heaps`) must NOT be answered from a standing submission's asking
  (`watch::Tracked::take_now`). Runs CC1/CC2 took it from there and went with stale records
  (black/speckled faces, a rainbow-noise shirt, from world load on). This guard is why our
  form is safe and a naive "accept ANY round" port would not be.
- The GATE (CODE, `queue/behind.rs:1044,1057-1063`): the behind lane (`on()`) needs
  `VICTORY_ASYNC_SUBMIT=1 || thin::wanted()` AND `started()` = `late_free_present() && cuts()`.
  `late_free_present` is the relay's present-ahead path. With relay OFF (the arm), `started()`
  is false, the lane does not run, `PUT_AT` stays 0, and heap_ticket falls back to
  LAST_ENQUEUED. The code comment (`descriptor.rs:353-355`) records that with the latest
  submit call for every submission (run CC1), a round begun after it was still to come
  nearly every time and NOTHING was saved. So heap_ticket without the behind lane is inert.

Mechanism: this is NOT a new port. The lever is:
(a) Confirm by count whether the behind lane runs in the A/B arm (relay + cuts + THIN). If
    not, heap_ticket cannot pay, and enabling it is pointless until the substrate is on.
(b) With the substrate on, enable `VICTORY_HEAP_TICKET=1` and read TICKETS[0]/[1]: how many
    submissions find a covering round already over (saved wait) vs wait for one.
(c) Residual (only if the count shows a gap): a round begun after handoff that is refused
    because `enqueued == 0` (PUT_AT not set on some path). If so, extend `preparing_put_at`
    coverage to that path behind `VICTORY_HEAP_ROUNDS_COVER=1`, keeping the take_now guard.
    Do NOT relax the guard to "accept any round" (that is the CC1/CC2 stale-record bug).

Contract map:
- CP-A25 (writes before the submit call must be seen): a covering round must hold every
  record the title wrote before its submit call. The take_now guard ensures the round reads
  the heaps as they are, not a stale asking. KEPT (with the guard). Test: must-fail below.
- CP-A2 / GX-A12 / GX-A21 / PB-18 (read moment SILENT; told-done window): the round mirrors
  records to host descriptors before send; the card reads them at execution. A round begun
  after handoff is legal while no done signal for that submission reached the title. The
  heap-sync is host-side mirroring of title-written records, not a live-memory DMA read, so
  PB-18's source-epoch rule applies to the records' bytes: they must be the submission's
  epoch. KEPT if the round covers the handoff and the take is fresh. Counted.
- CP-A13 (may not skip re-reading a slot without a stamp): the round mirrors changed slots
  via write-watch pages (`descriptor.rs:456-464`); a slot with no stamp is re-read. KEPT.
- GX-A30 / descriptor epochs (`descriptor.rs:371 title_submitted`, heap_ticket): the epoch
  is the submission's; keeping a round across epochs is NOT what this does (it accepts a
  round begun after THIS submission's handoff). KEPT.
- SILENT: the exact moment the card reads a descriptor record (CP-A2). Counted, not assumed.

Fail-closed refusals:
- `enqueued == 0` and no PUT_AT -> ask a fresh round (old path), count. Never accept a round
  that might predate the handoff.
- The round's take would be answered from a standing asking (take_now) -> refuse the cover,
  ask a fresh round (the CC1/CC2 guard). This refusal is the safety property, not a bug.
- Behind lane not started -> heap_ticket inert, old path. Count it (so a zero is explained).
- Default off (`VICTORY_HEAP_TICKET` unset) = ask a round per preparation, byte-identical.

Switches:
- `VICTORY_HEAP_TICKET=1`: EXISTING switch, enable in the A/B arm (no new code for the core).
- `VICTORY_HEAP_ROUNDS_COVER=1`: only if the count finds a PUT_AT coverage gap; extends
  `preparing_put_at` to the missing path, keeps the take_now guard. Default off.
- Count line: `descriptor.rs:753` TICKETS[0]/[1] (already printed when heap_ticket on).
- The A/B arm must also carry the relay/async substrate (`VICTORY_RELAY=1`, cuts, THIN) or
  the lever is inert; that substrate has its own cost and is a separate decision (section 6).

---

## 3. Must-fail controls and positive canaries (per lever), and what breaks the picture

A test needs a case that MUST FAIL (CONDUCTOR step 7). A zero without a positive control
proves nothing. Each lever gets must-fails (the bug it must catch) and canaries (the proof
the mechanism ran). The picture-break risks are named with their guard.

### Lever 1 (pack/prune)
Picture risk: DESCRIPTOR STALENESS / WRONG MATERIAL. A valid-looking descriptor index that
selects the wrong material is NOT caught by a bytes-differ contract alone (settled finding,
zero-copy.md section G: the canary must assert EXPECTED MATERIAL BYTES). A pruned slot a
stage actually reads, or a packed record served after its backing generation moved, shows
the wrong texture/material with a perfectly valid index.
- Must-fail M1: a stage reads slot k; PRUNE emits a table without k -> the draw reads null /
  wrong material. The test supplies the expected material bytes and asserts them; it MUST
  fail if k is pruned. (Guards CP-A13, PB-19.)
- Must-fail M2: remap/replace the source page after a packed record is made (generation
  moves); serve the old packed record -> wrong bytes. MUST fail; the pack cache must
  invalidate on generation (PB-4).
- Must-fail M3: two VAs over one physical page packed at two offsets resolve different bytes
  -> MUST fail (PB-1/PB-2/PB-19, AL-1/3).
- Must-fail M4: a packed root parameter set over the 64-dword cap is emitted instead of
  refused -> MUST fail (root cap, fail-closed to tables).
- Must-fail M5: reset the list right after Execute while a flight reads the packed upload
  block; the block is freed early -> the flight reads freed memory. MUST fail (CP-A5/A12,
  PB-7, PB-18 route (a) retention to the consuming fence).
- Must-fail M6: refresh the packed block while a flight reads it (a later submission's
  bytes) -> PB-18 violation. MUST fail; the block is frozen before submit returns and never
  refreshed while active.
- Positive canary P1: with PACK on, a bind that would exceed the cap emits ONE root SRV and
  the shader reads the expected material bytes from the packed block (assert bytes, not just
  a non-null index). With PACK off, the same bind uses the table path and reads the same
  bytes. P1 proves the pack ran AND is correct.
- Positive canary P2: PRUNE on, slots-emitted < slots-declared for a stage with unread slots,
  and every READ slot still present (the read set from the tracer). A no-op prune (emits all)
  fails P2's inequality; a over-prune (drops a read slot) fails M1.

### Lever 2 (MAP_CHEAP residual)
Picture risk: EVICTION OF A LIVE PAGE. Evicting a page the title may still write (WT-A1)
turns a legal store into an AV (WT-A3); evicting a source page a copied mapping still uses
(MEM-A23) shows stale/torn geometry. A background eviction thread racing the mapping job can
also invert the lock order (PB-9) and deadlock.
- Must-fail M7: evict a committed writable title page; the title then stores to it -> AV.
  MUST fail (the eviction must refuse live committed title memory, WT-A1/A3).
- Must-fail M8: evict a source page while a copied mapping (CopyPageMappings) still uses it,
  before the consuming flight landed -> the mapping reads freed/stale pages. MUST fail
  (MEM-A23, PB-7 both edges).
- Must-fail M9: evict through one VA of an aliased page; the other VA resolves different
  bytes -> MUST fail (MEM-A16, AL-1/3, PB-2).
- Must-fail M10: the background eviction thread takes VIEWS then GUARDS while the mapping
  job takes GUARDS then VIEWS -> deadlock. MUST fail (PB-9 lock order acyclic; a deadlock
  control with a timeout).
- Must-fail M11: trim PHYSICAL takes so a between-range title mapping call is starved past
  the bound -> the title's map call waits unbounded. MUST fail (the fairness yield
  `let_the_waiters_in` bound is kept; PHYSICAL_WAITERS reaches 0).
- Positive canary P3: with MAP_CHEAP on, eviction ms on the submit/mapping thread drops
  (counted) AND the in-place reuse rate is unchanged (view_matches hits the same), AND a
  known past-bound page IS evicted (the eviction counter > 0). A no-op (evicts nothing)
  fails P3's counter; an over-eager eviction fails M7/M8.
- Positive canary P4: PHYSICAL takes per batch < per-page count with coalesce on, and
  PHYSICAL_WAITERS still drains (no starvation). Proves the trim ran without breaking fairness.

### Lever 3 (heap-ticket / rounds cover)
Picture risk: HEAP-SYNC RACE / STALE RECORDS. The CC1/CC2 case (CODE, `descriptor.rs:357-363`):
a round whose take is answered from a standing submission's asking is told nothing was
written, and the submissions it covers go with stale records (black/speckled faces, a
rainbow-noise shirt, from world load on). Accepting "any round after handoff" without the
take_now guard reintroduces this.
- Must-fail M12: a round begun after handoff whose take is answered from an older
  submission's standing asking (take_now) covers a submission whose records changed ->
  stale records. MUST fail; the cover is refused and a fresh round asked (the guard).
- Must-fail M13: a round begun BEFORE the title's handoff is accepted as covering -> the
  submission's pre-call writes are missing. MUST fail (CP-A25; ROUND_COVERS > enqueued is
  required, `descriptor.rs:322`).
- Must-fail M14: a title write to a record made before the submit call is not seen by the
  covering round -> MUST fail (CP-A25 duty; the round reads the heaps as they are).
- Must-fail M15: heap_ticket enabled with the behind lane NOT started, and the count claims
  a saved wait -> the claim is false (PUT_AT=0, LAST_ENQUEUED fallback, nothing saved per
  CC1). The count MUST report TICKETS[0]=0 / inert, not a prize. (This is the
  "is the counter blind to what we fear" check.)
- Positive canary P5: with the substrate on and heap_ticket=1, TICKETS[0] > 0 (submissions
  that found a covering round already over) AND the records they read equal the bytes the
  title wrote before handoff (assert bytes on a known record). A zero TICKETS[0] with the
  substrate on means the lever did not run; a non-zero with wrong bytes means M12/M14 fired.
- Positive canary P6: an injected premature reuse / stale-asking on the round path IS
  reported by the guard (the refusal counter > 0). Proves the guard is live, not bypassed.

Cross-lever canary (the wrong-material lesson): every picture assertion supplies EXPECTED
BYTES (a known material/record), not just "a valid index" or "the game still runs". The
two-track rule (WORKBOARD 19:46): a perf change is not accepted because the game runs; it
needs its contract check. These canaries are that check.

---

## 4. Staged build plan (one commit each, switch-gated, default off = byte-identical)

Each stage is one commit on its own branch off the current baseline, behind a switch, off =
byte-identical old path, with targeted unit tests including the must-fails above. The
integrator merges into ONE exe (section 5). No stage runs before the count answers its
question. Risk class per stage (HARD rule: default I_Lim/U_Lim, never H_Lim without proof).

- Stage 0 (COUNT, no behaviour change): `VICTORY_DESC_COUNT=1` + `VICTORY_MAP_COUNT=1` +
  enable the existing TICKETS line. Adds: fresh tables/frame, slots emitted vs read,
  submit-thread table-wait ms, pack-eligible binds, mapping-job ms, PHYSICAL takes/waiter-ms,
  in-place reuse rate, eviction ms/location, behind-lane-on flag, no-room refusal count.
  One commit, count only, off = one read per hook. Risk: I_Lim (counters). This stage decides
  whether stages 1-3 are worth building and bounds their prize. It is the answer to the
  pool-refute double-count lesson: measure OUR thread-ms before claiming donor ms.
- Stage 1 (PRUNE): `VICTORY_TABLE_RECORDS=1`, emit only stage-read slots. Descriptor/draw
  only, NO shader change. Must-fails M1, M2 (generation), canary P2. Risk: I_Lim
  (implementation); U_Lim (whether the tracer read set is complete for every stage). Fail-
  closed to full emit when the read set is unproven. Smallest live step of lever 1.
- Stage 2 (PACK): `VICTORY_BUFFERS_AT=2`, one root SRV over packed upload views + shader
  resolve support. Must-fails M3-M6, canary P1. Risk: I_Lim (shader+descriptor+upload
  implementation); U_Lim (our payoff, and whether the packed resolve inflates DXIL on the
  GPU-bound config, DIAGRAM-TASKZERO-1's descriptor-resolve chain). This is the largest
  change; it is built only if stage 0 shows a submit-thread table-wait worth cutting. It
  touches the shader descriptor-resolve path, so it must be checked on BOTH configs (our
  CPU-bound S profile and the GPU-bound 1440p RT profile) before any default change.
- Stage 3 (MAP residual): `VICTORY_MAP_CHEAP=1`, background eviction + PHYSICAL trim.
  Must-fails M7-M11, canaries P3/P4. Risk: I_Lim (scheduling/lock implementation); the
  live-page hazard is a correctness risk guarded by WT-A1/A3 + MEM-A23 + fence-gating, not
  an impossibility. Built only if stage 0 shows mapping-job/eviction ms on the submit thread.
- Stage 4 (HEAP rounds): enable existing `VICTORY_HEAP_TICKET=1` in the A/B arm WITH the
  relay/async substrate; count TICKETS. If a PUT_AT coverage gap is found, one commit
  `VICTORY_HEAP_ROUNDS_COVER=1` extending `preparing_put_at`, keeping the take_now guard.
  Must-fails M12-M15, canaries P5/P6. Risk: I_Lim (enable existing + substrate dependency);
  U_Lim (residual gap). The substrate (relay/async) is a separate decision with its own cost
  (section 6); this stage does not turn it on by default.
- Stages 5+ (READ_AHEAD, FETCH_ON_CARD, KNOWN_ALL/LIST_KEEPS/ROOT_KEPT residual): NOT built
  until their counts (stage 0 extensions) answer the payoff and the path questions. Each is
  U_Lim until measured. They are listed in section 1 with their hooks; no commit is planned
  here because the prize is unproven and overlaps banked mechanisms.

Order rationale: count first (stage 0), then the cheapest live descriptor step (prune,
stage 1), then the pack (stage 2) only if the wait is real, then the map residual (stage 3),
then the gated heap-ticket (stage 4). The donor's headline order (pack first) is NOT
followed blindly because our CPU and banked switches change the payoff.

---

## 5. Honest payoff estimate for OUR config, and the measurement plan

### 5.1 Payoff (ESTIMATE, labelled, NOT donor ms)

Frame: preparing ~24 ms (copies ~10.9 + non-copy ~13), GPU ~10.4, OFF ~42.4 ms matched
(MEASURED, brief). The levers attack the non-copy ~13 ms and the submit-thread waits, not
the copies (the copy/memory path is banked, section 6).

- Lever 1 (prune+pack): THEIRS 227->195 ms translating CPU (32 ms) on a weaker CPU, 8
  threads, ~26,800 fresh tables/frame. OURS: `table_same` already on, THIN parallel
  translation on a 16-core CPU, and the submit-thread heap-sync wait is MEASURED ~0.63 ms
  (DESC-SITES). The pack/prune prize is the submit-thread TABLE-wait (a different wait, not
  yet measured) plus list-thread relief. ESTIMATE 0-4 ms of the non-copy prepare, bounded
  by stage 0's table-wait count. If the table-wait is small (as the heap-sync wait is), the
  prize is small. U_Lim until counted. Do NOT carry the donor 32 ms.
- Lever 2 (map residual): THEIRS -1.28 ms submit. OURS: coalesce+in-place reuse already on;
  residual = eviction/lock ms. ESTIMATE 0-1.3 ms, bounded by stage 0's mapping-job count.
  I_Lim.
- Lever 3 (heap rounds): OURS MEASURED ceiling ~0.63 ms submit wait (DESC-SITES), and only
  with the relay/async substrate on (inert otherwise, CC1). ESTIMATE 0-0.6 ms. I_Lim/U_Lim.
  Do NOT carry the donor 1.07 ms.
- Levers 4-6 (KNOWN_ALL residual, READ_AHEAD, FETCH_ON_CARD): ESTIMATE 0-1 ms each after
  count, overlapping banked mechanisms; U_Lim. The ~10 ms settle wait is NOT theirs (SETTLE
  lane).
- Lever 7 (RT reserve): 0 ms (already 1536, below the donor 1792). CODE/MEASURED.

Honest total for THIS brief's lever set: ESTIMATE ~1-6 ms of the 24 ms prepare, dominated
by lever 1 IF the table-wait count shows it, plus ~1 ms map residual and ~0.6 ms heap
rounds. This is NOT the donor's headline. The single largest OUR-config CPU lever found
today is the ~10 ms settle wait (UB=0), which is outside this list and already being counted
separately; the integrator should weigh this port against that lane, not add them blindly.
Every number here is an ESTIMATE pending stage 0; none is MEASURED for our config yet.

### 5.2 Measurement plan (ONE merged exe, ONE A/B at the SHOP spot, matched draws, Coz)

- ONE exe: the integrator merges stages 0-4 (all new switches DEFAULT OFF) into one exe,
  fresh byte copy per run, own name (not the other session's victory.exe). Off = byte-
  identical to the baseline; the first A/B phase is all-new-off.
- ONE A/B at the canonical SHOP spot: [-2029.14, -5326.99, 5.98, 0], noon, 256 lists,
  save data-9376 (memory: measurement-spot-shop-front; NOT the road spot the old zero-copy
  A/Bs used). Matched draws (ab.py fit), gameplay camera held, teleport each phase. The
  shop is the fps bar; a road/load/cutscene scene is a SEPARATE later check (the shop verdict
  says nothing about the road, DESC-SITES reopen condition).
- Phases (interleaved ABAB, live switches where possible): all-off baseline; then
  TABLE_RECORDS=1; then BUFFERS_AT=2; then MAP_CHEAP=1; then HEAP_TICKET=1 (with the
  substrate arm); each against the all-off baseline, draws matched within 5% or void.
  Count stage (DESC_COUNT/MAP_COUNT) runs in BOTH arms so the overhead is paired.
- Coz causal profiling (memory: use-causal-profiling-extensively): `VICTORY_COZ` on the
  prepare/descriptor regions (table make, bind/table-wait, heap-sync, mapping job, refresh).
  The matched-draws fps delta per region = the causal frame-ms, so we optimize the top
  causal lever, not the upper-bound ms. This is how the "which thread is the ms on" question
  is answered decisively rather than by summing thread totals.
- Log filter (the missing-pace-line lesson, WORKBOARD 19:46): the exp json carries the filter
  AND each count's target; the run script greps the first 60 s for each expected line
  (descriptor TICKETS, table counts, mapping-job, PHYSICAL, behind-lane, no-room) and
  STOP-RUNs (void) if one is missing. `victory_gpu::host`, `descriptor`, `throttle`, `queue`
  must all be in the filter. A count that prints nothing is UNKNOWN, never 0.
- Noise floor: ~0.4-1.2 ms (count launch / harness). A delta under ~1.2 ms is UNRESOLVED,
  not zero. The heap-rounds ceiling (~0.6 ms) sits under the floor: it needs Coz causal
  attribution or a longer paired run, not a single A/B pair, to claim.
- Locks/runs (CLAUDE.md): before the measured run `tools\lock wait-idle --gate 20 --owner
  MAX`; GAME-LOCK while it runs; recorder ON; end as soon as the question is answered
  (STOP-RUN). Builds through `tools\lock run`. Tests via `python -I tools/check.py
  <worktree> --base C`; quote its WORKBOARD line, never hand-write "passed".
- Ledger: `ledger.py seen --exe <sha> --switch K=V` before queueing; ingest-run + a verdict
  row after. Two tracks kept separate: this is PERFORMANCE; the PB-18 done-ladder /
  snapshot-audit correctness work is its own launch, not credited ms here.

---

## 6. What NOT to do

- Do NOT copy or merge donor code. Ideas-only re-implementation behind our switches. No
  donor handle, credit, code, file or commit in our tree, notes or releases. Port plans stay
  INTERNAL (never on upstream issues; memory: no-port-details-on-issues).
- Do NOT touch the banked memory/zero-copy path: lowprivate, L0 (LOW_L0_DMA), ask_flush,
  GPU_RO_LEAVES, unified_back/keep_stores, the placement heap, the ring. The memory win is
  done (both pool refutes + the diagram). These levers are submit/descriptor CPU, not memory.
- Do NOT double-count mechanisms already in the tree:
  - `VICTORY_PAGE_MAP_COALESCE` (default ON) IS MAP_RUNS + UNMAP_LATER=keep. Do not port it
    again; build only the eviction/trim residual.
  - `VICTORY_TABLE_SAME` (release default 1) + the `fresh_tables` AddressHash memo +
    `tabled_keep` + `DynamicBits` are part of KNOWN_ALL/LIST_KEEPS/ROOT_KEPT. Build only the
    residual (per-stage precompute, across-epoch keep, refs-to-reset), and count it.
  - `VICTORY_HEAP_TICKET` IS the HEAP_ROUNDS_COVER mechanism. Enable/verify it, do not
    re-implement it; and do not relax its take_now guard (the CC1/CC2 stale-record bug).
  - The S-profile RT reserve is ALREADY 1536 (`release_defaults.rs:225`), below the donor
    1792. The 3072->1792 lever is not applicable. Do not lower below 1536 without the
    no-room count (`draw.rs:3604`); the reserve is room kept FOR render targets.
- Do NOT change frame pacing defaults without the user's sign-off: throttle level 0,
  present_drain, origin/flip ticks (GX-A21/A23/A25, CP-A16; SILENT, title-visible). The
  heap-rounds lever depends on the relay/async substrate; turning that substrate on is a
  separate decision with its own cost and contract check, not a default flip in this port.
- Do NOT enable `VICTORY_HEAP_TICKET` (or claim its prize) without the behind lane running
  (relay + cuts + THIN). Without it, PUT_AT=0 and nothing is saved (CC1, CODE). A count that
  reports a prize with the lane off is blind (M15).
- Do NOT carry donor ms as our estimate. The donor 227->195 ms, 34->8 rounds, -1.28 ms,
  13-40->3-5 ms are THEIRS on another rig/config. Our ceilings are bounded by our own
  counters (DESC-SITES 0.63 ms submit heap wait; the table-wait and mapping-job counts).
- Do NOT declare any of this impossible. Every limitation is I_Lim (implementation cost/
  risk) or U_Lim (unmeasured), labelled. A refute's DO NOT BUILD is a cost/risk verdict
  (I_Lim), never H_Lim. The pack route's shader-resolve inflation on the GPU-bound config
  is U_Lim (unmeasured here), not a hardware wall.
- Do NOT accept a perf change because the game still runs (two-track rule). Each live switch
  needs its contract canary (expected material/record BYTES, not a valid index).
- Do NOT build stages 1-4 before stage 0 answers the payoff. The DESC-SITES lever was
  DO-NOT-BUILD on today's numbers after a stale 13 ms figure; the same discipline applies
  here (count first, our thread-ms, not the donor headline).
- Do NOT post technique-port details, addresses, switch plans or donor names to upstream
  issues. Scrub rules apply to anything public; this note is internal.

---

## 7. Open questions for the refuters (CONDUCTOR step 3 lenses)

For lens (a) contract/data loss:
- Is the tracer read set provably complete for every stage (PRUNE), or can a stage read a
  slot the tracer missed (M1)? What about indirect/index-picked buffer views
  (`heap_buffer_pass`) whose reads are computed, not static?
- Does the packed upload block satisfy PB-18 route (a) (frozen before submit returns, held
  to the consuming fence, never refreshed while active), or is it a queued live read (the
  measured FAIL config)? Where exactly is it frozen and released?
- Can background eviction (MAP_CHEAP) ever target committed writable title memory (WT-A1)
  or a source page a copied mapping still uses (MEM-A23)? Is the fence gate BOTH edges
  (PB-7)? Is the lock order provably acyclic with the new thread (PB-9)?
- Does accepting a covering round (heap_ticket) ever miss a pre-call write (CP-A25) if the
  take_now guard has a path it does not cover?

For lens (b) cost/evidence/can-fail:
- Is the submit-thread TABLE-wait (lever 1's prize) actually on the frame critical path, or
  is it hidden behind THIN parallel translation like the heap-sync aside total? Would Coz
  show a causal frame-ms, or only an upper bound? (The SETTLE-WAIT-REFUTE-B P0: prep + wait
  vs frame ms; do not assume a thread total is a frame prize.)
- Is the mapping-job ms (lever 2) on the submit thread or the title's mapping call thread?
  The donor -1.28 ms is "submit-thread"; ours must be counted on the right thread.
- Would the tests pass if the claim were false? Each must-fail above has a positive canary;
  check the canary asserts EXPECTED BYTES, not a non-null index or a non-zero counter.
- Is anything measured in only one scene (shop), one card, one driver? The pack's shader
  resolve must be checked on the GPU-bound 1440p RT config too (DXIL inflation,
  DIAGRAM-TASKZERO-1), not only our CPU-bound S profile.
- What is the cost in ms against today's, not megabytes? The pack adds an upload block per
  draw (CP-A11/A12): its arena cost and the shader-resolve cost must be in the estimate, not
  just the table-count cut.

---

## 8. Handback

Note: `W\SUBMIT-DESCRIPTOR-DESIGN-1.md` (this file). Design only, no build/run/push/exe.
Next per CONDUCTOR: MAX launches two independent Sonnet refutes (lens a contract/data-loss,
lens b cost/evidence/can-fail), told neither the author's hope nor each other's work; answer
every P0/P1 in this text with a named failing test; repeat on a changed design; then build
stage 0 (count) only, review the diff independently, MAX reads it, then ONE merged exe +
ONE shop A/B. The integrator re-reads the newest scout-applied drop and SCOUT-INTEL before
the build batch (none dated 12-02 was present at design time; the board tail incorporates
the latest picks).

One-paragraph summary: For our CPU submit-bound S-profile config (prepare ~24 ms, copies
~10.9 ms banked), the donor submit/descriptor levers are re-ranked against the actual tree
(build-ringbook 71b06a266): the descriptor pack/prune (BUFFERS_AT=2/TABLE_RECORDS=1) is the
only genuinely un-banked potentially-large lever, but its prize is the submit-thread
table-wait, not the donor's 32 ms translating CPU, and must be counted first; MAP_CHEAP's
core (run-based mapping + in-place reuse) is ALREADY ON via VICTORY_PAGE_MAP_COALESCE, so
only the background-eviction/PHYSICAL-trim residual is new (~0-1.3 ms estimate);
HEAP_ROUNDS_COVER ALREADY EXISTS as VICTORY_HEAP_TICKET (off in the arm, inert without the
relay/behind-lane substrate, measured ceiling ~0.63 ms submit wait, with a take_now guard
that a naive port would break); KNOWN_ALL/LIST_KEEPS/ROOT_KEPT are partly banked
(table_same, fresh_tables memo, tabled_keep); READ_AHEAD/FETCH_ON_CARD are unmeasured
count-first incrementals overlapping refresh_front/relay_copy; and the S-profile RT reserve
is ALREADY 1536, below the donor's 1792 target, so that lever is done. Honest total estimate
~1-6 ms of the 24 ms prepare (ESTIMATE, pending stage 0), not the donor headline; the larger
~10 ms settle wait is a separate lane already being counted. Plan: stage 0 count
(DESC_COUNT/MAP_COUNT/TICKETS), then prune, then pack (shader+descriptor, both configs),
then map residual, then enable heap-ticket with the substrate; each one commit, switch-gated,
default off byte-identical, with must-fail controls and expected-material-byte canaries;
ONE merged exe, ONE matched-draws A/B at the shop spot [-2029.14,-5326.99,5.98,0] noon 256
lists data-9376, Coz on the prep/descriptor regions, log filter checked. Every limitation
labelled I_Lim/U_Lim, nothing declared impossible; no donor code copied, no banked memory
path touched, no pacing default changed without sign-off, port plans internal.

## Corrections after refutes A (135f07b5) + B (243c9a45): BUILD-COUNT-ONLY, stage 0 revised
Both refutes: stages 1-4 DO-NOT-BUILD as written; stage 0 count only, with these corrections.
- P0 (A) PRUNE drops descriptor-array slots: draw.rs:5182-5204 emits whole 0..n because a shader
  may index past named entries; n from named offsets + bind-evaluable indexes only. Any prune
  must keep array slots; must-fail T-PRUNE-ARRAY (per-lane index, expected material bytes).
- P0 (A) PACK typed/strided view as raw record changes shader-read values (record carries
  format+stride, descriptor/host.rs:703); needs refusal + T-PACK-TYPED.
- P0 (A/B) HEAP_TICKET NOT inert: VICTORY_RELAY defaults 2 (relay on when unset, shadow.rs:2697),
  THIN=1 from launcher => behind lane live (run 190231 "prepared and sent by a thread of ours",
  4.1 ms/frame). PUT_AT set (behind.rs:495). VICTORY_RELAY=1 advice would DOWNGRADE relay to
  stage 1 (host.rs:4193) - do not. Acceptance test never bounds by a done signal (T-TICKET-DONE).
- P0 (B) stage 0 "submit-thread table-wait" is the WRONG thread: with the lane on, title Execute
  returns at queue.rs:588; lane blocks on recordings (behind.rs:730/759); table making runs in the
  8-thread translation pool (42,337 calls, 123.9 ms all-thread). Stage 0 must count translation ms
  per kind AND per thread, the lane wait on recordings, the present wait, and Coz causal frame-ms.
- P1: lever 2 (map residual) has no referent (no kept-page set/eviction in xmem; PHYSICAL already
  once/batch xmem.rs:2116-2126; views-lock wait 0.52-0.67 ms/s); MAP_DECOUPLE=3 banks part.
  Lever 3 (heap ticket) prize 0.11-0.63 ms, under the 1 ms bar. tabled_keep wrongly called banked
  (default off). 64-dword root cap is a host limit (I_Lim), not in docs/contracts; tables are not
  root parameters. Pack switch must enter the shader cache key (lower.rs:1716). Prune eligibility
  narrower (index-picked views; SKIP_UNREAD_TWINS off). Stage 0 cannot print TICKETS with switch
  off (descriptor.rs:323,750) => a zero is UNKNOWN; add computed-index share, done rung, eviction
  existence, thread attribution. The ~10.3 ms settle wait is the largest wait but its causal frame
  value is unproven (SETTLE lane, measured separately by exp-settle-count).
- Stage 0 (count only) is the approved next step; it changes nothing. Stages 1-4 stay parked
  (I_Lim cost/risk), re-design after the count + the settle causal measurement.
