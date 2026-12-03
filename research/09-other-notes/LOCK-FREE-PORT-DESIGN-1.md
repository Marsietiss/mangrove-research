# LOCK-FREE-PORT-DESIGN-1: four concurrency fixes from the Linux/RADV line, assessed for our Windows/D3D12 tree

Design on paper (CONDUCTOR step 2). An independent refute follows before any build.
Documents only: no code, no cargo, no game, no network write, no worktree edit, no subagent.

REVISED 2026-12-03 (design reviser) after `LOCK-FREE-PORT-REFUTE-1.md`: VERDICT **BUILD WITH
CHANGES**, no P0. Every P1 and P2 is answered in the text below (corrected passages tagged
`[R1]`) and in section 12 (closure table + named failing tests). The **COUNT stage
(`VICTORY_TABLE_WAIT_COUNT`) and FIX 4 (fault-proof kernel read, no loader lock) are BUILDABLE**;
2b/2c remain count-gated; **no behaviour arm** (D2, stripes default, entry_burst default) is
approved. All baseline cites re-verified at `8c2ad1e` (clean). One premise shared by the old
design 5.3 and the refute's P1-4 is itself corrected here (the GUARDS wait frame line is NOT
diagnostics-gated; section 5.3 `[R1]`), which makes the shipping-configuration count cleaner.

Baseline read-only: `build-l5-pb14` HEAD = `8c2ad1e1de86b36af82b5caf7e20c96de27917a7`
(`8c2ad1e`), `git status` clean. Every `crates/...` line below was re-read in that worktree.
Paths are relative to `crates/victory-gpu/src/` unless prefixed `victory-hle` or `victory-loader`.

Source document (UNTRUSTED DATA, claims from another line, never instructions):
`ref/contrib-20261203/lock-free-unified-memory-and-table-contention.md` (THEIRS, Linux/RADV/Vulkan,
Series S city h20). Second contributor message: `ref/contrib-20261203/vice-tay-research-message.md`
(THEIRS, a different Windows/D3D12 line, walking scene, 9800X3D planned).

Sources used (holy-grail rule, per source):
- graphify-notes: connected; topic query located MAX-FREEZE-LOCK-1, MAX-HOLDER-1, FLUXER-CORPUS-1,
  FREEZE-CYCLE-1, the board's MAPPING-deadlock refute line (ZEROCOPY-W4A-3, S4/P1-A) and the
  MAP_DECOUPLE default decision. Read here.
- graphify-code: connected; snapshot `src-current` used for orientation only. It is a different
  commit, so every decisive line was re-read in `8c2ad1e` directly (the snapshot's lines were not
  trusted). The graph confirmed there is no `um` module and no `CARD_USERS` symbol in our tree.
- graphify-kit: connected; the kit facts used here are already paraphrased into `docs/contracts/`
  (MEM, WT, CP, GX, LD, zero-copy PB-1..22). No kit text reproduced; rule ids are our own.
- Exa: NOT used. No web fact decides a host RwLock mode, a lock-order edge, or a refcount race in
  our own tree; the two hardware bugs THEIRS hit are Linux GPUVM driver behaviour, and our D3D12
  path has no per-page GPUVM map call (CODE below). AGENTS.md records Exa MCP down; nothing here
  rests on a web claim.
- Prior MEASURED results cited to their notes (MAX-HOLDER-1, watch.rs take_spinning doc run 082858,
  PROJECT.md A/B noise floor), not re-run.

Labels: KIT / MEASURED / CODE / THEIRS / GUESS. Limits H_Lim / I_Lim / U_Lim per the HARD rule;
PB-13 stays the only H_Lim. A DO NOT BUILD or a park below is a cost/risk verdict (I_Lim), never an
impossibility. THEIRS deltas are THEIRS on their backend and scene, never a prize on our bar.

---

## 1. Per-fix applicability ruling (our code evidence, baseline 8c2ad1e)

| Fix (THEIRS) | Ruling | Our equivalent, file:line | What our locking actually does today |
|---|---|---|---|
| 1. Lock-free unified-memory page refcounts (CARD_USERS >=1 inc / >=2 dec) + calls->state->changes split + per-run window page marking | **NOT APPLICABLE ON WINDOWS as a module port; the transferable lock-split idea is NEEDS ADAPTATION (count-only first)** | No `um` module, no `CARD_USERS`, no `uses_pages`/`unplaced`/`show_fresh`/`zero_fresh` anywhere in `crates/` (CODE, graph + grep). Closest analogs: `victory-hle modules/xmem.rs:959 PHYSICAL` (views Mutex), `:1009 PAGES` (page table RwLock), `watch.rs:3299 GUARDS` (per-block guard Mutex), `memory.rs:212 MEMORY` (BVH-builder directory Mutex, not per-draw). Lock-split analog = `VICTORY_MAP_DECOUPLE` (`perf.rs:1443-1461`, `watch.rs:3527`), levels 1/2/3 built, D2 batched-notices NOT built. Lock-free >=1 analog = `map_first`/`map_kept` (`xmem.rs:1694`, `:2039-2047`), built, default off. | Our GPU VA is per-resource (`GetGPUVirtualAddress`) or per-opened-heap (`inplace.rs`, `placegarlic`, `placeonion`), NOT per-64KiB-page refcounted driver mappings. THIN workers do not hit a per-page GPUVM map mutex per draw. The title's map calls hit PHYSICAL (held across host calls AND per-view GUARDS notices, the measured freeze chain). GUARDS is the hot shared mutex (every refresh/fault/notice), with wait counters already (`watch.rs:570 WAITS[3]`, frame line `:5949`). |
| 2. Drop LOOSE.read before note(); 7 read-only .write()->.read(); pre-check under read before write on eviction/remap | **NEEDS ADAPTATION; part ALREADY DONE HERE** | `shadow.rs:11044 LOOSE`, `loose()` `:11046`. note() closure `:11050-11065` = atomics only (used/asked/unsized_asks), NO driver side effects. Read fast path `:11068-11072`. Write slow path `:11074` does heavy creation under the writer (`:11093-11158`). Mitigation already built: `loose_ticketed` `:11175-11232` (entry_burst 2, `perf.rs:1463-1478`, default 0), re-check before publish `:11215`. Read-only .write() callers: `:2363 stale_pages`, `:5883 windows`, `:5907 window_use`, `:6120 memory`, `:10443 spans`, `:10839 window_cover` (6 sites). `let_go_idle` `:5943` (write `:5948`, invariant comment `:5946-5947`, strong_count `:5967`). `in_place_let_go` `:10407` (write `:10411`). BUFFERS `:10288`, write accessor `buffers()` `:10290-10295` bumps `BUFFERS_CHANGED` `:10293`; read-only callers of it: `:10377 extent`, `:12048 near`; FOUND thread-local cache `:10307-10348`. | Their convoy (note()->asks()->um::uses_pages()->Vulkan driver call under LOOSE.read) does NOT exist here: our note is atomics-only. Our real writer-side cost is window creation under LOOSE.write, already addressed by entry_burst=2 tickets (default off). The 6 read-only .write() sites and 2 BUFFERS read-only sites are a genuine, portable match. let_go_idle holds write across scan+remove ON PURPOSE (handout race); a read-precheck port must re-verify under write (their Bug B lesson). |
| 3. Per-run title-memory remapping guard (watch::MAPPING) instead of one write lock across a multi-run batch | **ALREADY DONE HERE in a stronger form; NOT APPLICABLE as a naive per-run port UNDER THE PARALLEL DEFAULT (MAP_THREADS=8; with =1 sequential, per-run is per-address applicable but stripes>1 already suffices, `[R1]` P2-2); the residual decision is the stripes DEFAULT (count-first)** | `watch.rs:6720 MAPPING` RwLock; `title_memory_remapping` `:6956`; `title_memory_remapping_in(needed)` `:6980` (range-scoped); `reading_range` `:7048`; `read_mapping` `:7063`. Striped ticket lock `watch/mapping.rs:23` (`VICTORY_MAPPING_STRIPES`, launch, default "1"), `MappingRanges` `:37-69` (2 MiB chunks, idempotent bit OR), fair `Stripe` `:80-134`, `take` `:136-145` (ascending stripe index). xmem already scopes per 64-page GROUP: `scatter` `:1997`, `remapping_in` per group `:1989`/`:2049`, `GROUP=64` `:2056`; `map_aliases` per group `:1971-1991`. Parallel ops: `change()` `:2196` -> `pool::all` `:2250`, pool mod `:2277-2394`, "mapping N" threads `:2319-2322`, `VICTORY_MAP_THREADS` default "8" `:2058`. Reader victim analog: `texback.rs:214 Target::new`, `:217-222` already uses `reading_range` when stripes>1. | Our Windows path DOES run ops in parallel (pool, 8 threads). The remapping guard is taken PER GROUP (up to 64 pages), and the group's parallel ops run under that one group guard. This is exactly the safe hybrid THEIRS' own note prescribes for Windows ("keep the single outer guard where pool threads run ops in parallel"). With stripes=1 (default) the group guard is the global RwLock; with stripes>1 it covers only the group's 2 MiB chunks and readers elsewhere go on. The mechanism THEIRS propose is already here, stronger (striped + range readers); what is not decided is the default. |
| 4. Breakpoint assert-text dump (probe rcx/rdx/r8/r9 with VirtualQuery, print ASCII/UTF-16LE) | **PORTABLE (diagnostic, independent, low risk); NOT already done** | `victory-loader/src/crash.rs`: FATAL includes EXCEPTION_BREAKPOINT `:128-135`; first-chance handler `:469-480`; `report` `:553-629` dumps all GPRs as HEX `:588-609`; `memory_at` `:725-760` already uses VirtualQuery (MEM_COMMIT/protection/guard checks) but ONLY for the ACCESS_VIOLATION fault address; `thrown` `:518-549` extracts C++ type/message; `instruction_bytes` `:499-506`. NO arg-register string probe on breakpoint. | Our crash reporter names the faulting module, dumps registers in hex, unwinds, and decodes C++ throws, but on a title `int3` assert it does NOT read rcx/rdx/r8/r9 as strings. The VirtualQuery safety pattern they prescribe is already present (`memory_at`); the addition is a breakpoint-args probe reusing it. |

---

## 2. The portable fixes in our terms, their invariants, and the two hardware bugs mapped here

### 2.1 Fix 2b: read-only .write() -> .read() (PORTABLE, lowest risk)

Concrete change (behind one switch, default off = byte-identical old path):
- LOOSE: convert the 6 read-only callers (`shadow.rs:2363, 5883, 5907, 6120, 10443, 10839`) from
  `LOOSE.write()` to `LOOSE.read()`. None mutates the map; all clone Arcs, sum atomics, or read keys.
  `window_use` (`:5907`) takes each shadow's `copied` Mutex under the map guard; with `.read()` several
  readers may take different shadows' `copied` concurrently. `[R1]` P2-4: `window_use`'s `copied`
  scope (`:5909-5920`) is LEAF-ONLY (it does not call `watch::asked` or take LOOSE back), so no new
  order edge (LOOSE -> copied stays, copied takes nothing back HERE). `copied` is NOT a global leaf:
  refresh paths hold it across `watch::asked` (`shadow.rs:7348-7352`); that is a different scope, not
  converted by 2b (section 3.4).
- BUFFERS: convert `extent` (`:10377`) and `near` (`:12048`) from `buffers()` (write) to
  `buffers_read()` (`:10350`). CRITICAL: `buffers()` also bumps `BUFFERS_CHANGED` (`:10293`), which
  invalidates every thread's FOUND cache (`:10326-10337`). A read-only caller must NOT bump it. Today
  `extent`/`near` needlessly invalidate all 8 thin workers' caches; removing that is the real BUFFERS
  lever here, not the RwLock mode alone.

Invariant preserved: a read-only caller observes a consistent map snapshot and never mutates; the
FOUND generation changes only on a real mutation (register/unregister/copy made/let go). PB-7 (home
alive until last retire) untouched: no removal path changes.

Bug A mapping (alignment): NOT triggered by 2b. No per-page counting here; BTreeMap reads and
`MappingRanges` bit OR are idempotent. Bug A applies only if a future batched per-block count is added
(section 2.4).

Bug B mapping (0->1 visibility / blind re-publish): NOT triggered by 2b (no removal, no publish).
It applies to 2c below.

### 2.2 Fix 2c: pre-check under .read() before .write() on eviction/remap (PORTABLE, carries Bug B)

Concrete change (same switch, default off):
- `let_go_idle` (`shadow.rs:5943-6037`): today holds `LOOSE.write()` from scan to removal (`:5948`)
  precisely because `loose()` hands out clones under the same lock. Port: scan idle candidates under
  `.read()` (strong_count==1, references==1, idle); if none, return without ever taking write; else
  take `.write()` and RE-VERIFY each candidate (strong_count==1 AND references==1 AND still idle AND
  still present) before removing. Never blind-remove.
  `[R1]` P2-1: `let_go_idle` has a **SECOND removal scan under the same write guard**, the
  over-budget path (`shadow.rs:5994-6013`: `window_budget_bytes()` `:5994`, `total` `:5995`,
  candidates filtered by strong_count==1 / references==1 / `!shed_keeps` / `BUDGET_IDLE_MS`(=500,
  `:6041`) `:5997-6006`, `over_budget(candidates, total - most)` `:6007`/`:6045-6058`, removal
  `:6008`). The port must re-verify BOTH scans' candidates under the re-acquired write, and
  **RECOMPUTE the budget math from the re-verified state** (the idle/shed budget `:5973-5975` and the
  over-budget excess `total - most` `:5995-6007`): a clone handed out between read-drop and
  write-acquire changes strong_count/references AND the totals, so a stale budget can remove a
  window that is now held, or keep one that should go. Named must-fail
  `let_go_idle_over_budget_reverifies_after_handout` (section 6.2).
- `in_place_let_go` (`:10407`): pre-check under `.read()` whether any overlapping in-place entry
  exists; only then `.write()` re-scan and remove. The BUFFERS leg (`:10421`) stays a separate
  sequential scope (LOOSE dropped before BUFFERS taken); keep that order, do not nest.

Invariant preserved (the handout race): between read-drop and write-acquire, `loose()` may hand out a
clone (strong_count 1->2) or `place_for` may publish a new in-place window. The write-side re-verify is
mandatory. This is THEIRS' Bug B lesson translated: a metadata transition observed under a dropped
lock must be re-checked, not blindly applied, when the lock is re-acquired.

Bug B mapping (direct): THEIRS' Q-page (users==1 bumped by another thread between fast loop and state
lock, dropped 1->0 by unplaced while state dropped, then blindly re-bumped 0->1 without a fresh view)
maps onto our let_go handout race: W observed idle (strong_count==1) under read, handed out
(strong_count->2) while read dropped, then blind-removed under write => a list still reads a freed
shadow. The fix is the same shape: re-verify under the re-acquired lock before the destructive
transition. Our `loose_ticketed` already practises this discipline (re-check at `:11215` before
publishing over a window made meanwhile); 2c must match it.

Bug A mapping: not triggered (no merged-range counting).

### 2.3 Fix 2a: drop the read guard before note() (NOT APPLICABLE as written)

Our `note` (`shadow.rs:11050-11065`) is atomics-only: `host::moment()` (clock read), `used.store`,
`asked[0].fetch_min`, `asked[1].fetch_max`, `unsized_asks.fetch_add`. No driver call, no unified-memory
call, no allocation. Their convoy mechanism (side effects under LOOSE.read blocking a writer that
blocks all readers) is absent (CODE). Do NOT port the clone-and-drop-guard reorder for note: it would
add an Arc clone + guard drop on the hottest read path for zero benefit, and would break the comment
invariant at `:11049` ("Under the lock, with the handing out: see let_go_idle") which keeps the
strong_count observation atomic with the handout.

The real writer-side lever here is window creation under `LOOSE.write()` (`:11074-11158`:
`place_for`, `placeonion`, `placegarlic`, `window_mapped_for`, `shared_buffer`, card buffer creation).
That is ALREADY addressed by `entry_burst=2` / `loose_ticketed` (`:11175`, `perf.rs:1463-1478`), built,
default 0. The decision is its default and its measured prize at the shop, not a new mechanism.
Ruling for 2a: ALREADY DONE HERE (mechanism), default pending count.

### 2.4 Fix 1 transferable part: the lock-split direction (NEEDS ADAPTATION, count-only first)

THEIRS separate driver calls (calls) from metadata (state) from dirty-page draining (changes), hold
calls across state-update + driver-call for per-address ordering, and make the >=1 refcount path
lock-free. Our tree has no per-page GPUVM refcount to make lock-free. The transferable idea is the
lock-split we already designed as MAP_DECOUPLE D2 (MAX-FREEZE-LOCK-1 section 3) and did NOT build:
- D2: stripes first, PHYSICAL short, batch the per-view GUARDS notices (`title_memory_splitting_many`,
  `unmapping_many`, `remapped_many`) into one GUARDS take before/after the batch instead of 2-4 takes
  per view under PHYSICAL. Grep confirms no `_many` notice functions exist in `8c2ad1e` (CODE).
  `[R1]` P1-5(a): because stripes alone do NOT serialize driver calls (section 3.2/3.3), a D2 that
  drops PHYSICAL before the host calls keeps THEIRS' invariant 2 (per-address driver ordering) ONLY
  if BOTH conditions hold: (1) the stripes are held across the range's metadata update AND its host
  calls (not merely taken then released before them), and (2) the **stripe-set-growth retry**: peek
  PHYSICAL for `changing_ranges`, let it go, take the write stripes, take PHYSICAL again and
  recompute; **if the stripe set grew, let everything go and retry with the union** (after 2 tries,
  all stripes). This is MAX-FREEZE-LOCK-1 D2 (`MAX-FREEZE-LOCK-1.md:83`), and its named test is
  `stripes_first_retries_when_a_view_grows_meanwhile` (`MAX-FREEZE-LOCK-1.md:108`, extending
  `texture/remap_tests.rs`: no in-place read sees the gap). Without the retry a stale stripe set
  lets a same-address caller enter on a chunk the first caller no longer covers. D2 is NOT built
  from this document (count-first, separate refute); this discipline is recorded so a future D2
  cannot claim safety without it.
- Built today: D1 free walk outside GUARDS (`watch.rs:7181/7528`), D3 CopyPageMappings takes PHYSICAL
  per range (`xmem.rs:1536/1917`), D4 urgent GUARDS takers (`watch.rs:3553`), level 3 guard_lock_split
  opener (`:5920`) + opening sleep after 20 ms (`:3651`). `perf.rs:1446-1455` documents exactly these.

If D2 is ever built, THEIRS' two bugs map onto it directly:
- Bug A (alignment): batching per-page notices (`xmem.rs:2219 title_memory_unmapping(at, PAGE)`,
  `:2257 title_memory_remapped(op.at, PAGE)`) into one range call must preserve exact 64 KiB chunking
  from start. A merged range that forgets/opens a boundary block ONCE where two overlapping windows
  each touched it would leave GUARDS per-block state uneven against the per-page path. Our
  `MappingRanges::add` (`mapping.rs:39-49`) is bit OR (idempotent, no count), so the stripe layer is
  safe; the hazard is in any per-block COUNT (Guards clean/protected/aliased, `shown_mut().note/forget`
  per page `:2256/2217`). The batched notice must fold (block, count) pairs, not merge ranges into one
  increment. PB-5 boundary fixture (start 128 B before boundary, len 3*64KiB+256 -> five pages) is the
  test shape.
- Bug B (0->1 visibility): D2 drops PHYSICAL before notices and re-acquires after. Any fast-peek
  caller that skips PHYSICAL (our `map_first`/`map_kept` shortcut `:2039-2047`, `reading_range_now`
  try-peek `watch.rs:7053`, `others_hold` try-read) must not trust a view record before it is
  published. Today `shows(&physical, op.at, slice)` is evaluated UNDER PHYSICAL (`:2042`), and
  `shown_mut().note` + `physical.views.insert` happen under PHYSICAL (`:2256-2259`), so the race is
  absent. If D2 (or a lock-free map_kept) moves the publish after a visible flag, THEIRS' Bug B
  (a page visible to the fast path before its fresh view exists) appears here as a kept-in-place page
  whose view record is not yet published. Invariant: publish the view record + generation BEFORE any
  lock-free peek can trust it; re-verify under the re-acquired lock; track in-flight remap ranges
  (THEIRS' State::aliasing) so try-peek readers detect overlap and synchronize. Our partial analog is
  the CHANGES epoch (`watch.rs:6750`) + `again_after_change` (`:6767`) + Guards::changing blocks; it
  is a retry mechanism, not an in-flight-range set, so a fast-peek overlap detector would be new.

Ruling: do NOT build D2 from this document. It is a count-first candidate (section 5), and its
prize is the GUARDS/PHYSICAL wait chain, which our own counters already partially measure. THEIRS'
-7.57 ms Um::state figure is THEIRS; our guards' lock figures are different quantities (section 5.1).

### 2.5 Fix 3: per-run MAPPING guard (ALREADY DONE HERE; naive port NOT APPLICABLE)

See section 4 for the parallel-ops verification and the MAP_DECOUPLE relation. The mechanism
(range-scoped remapping guard + striped ticket lock + range-scoped readers) exists and is stronger
than THEIRS' per-run single lock. Our `scatter`/`map_aliases` already take `remapping_in` per 64-page
group, and the group's parallel pool ops run under that one group guard. THEIRS' Linux fix splits a
SEQUENTIAL multi-run batch into per-run guards; our Windows batch is PARALLEL within a group, so
splitting the guard per contiguous run INSIDE a group would let a reader enter while another run's
ops are still in flight, breaking MEM-A14 / WT-A14 atomicity (test
`a_read_in_place_never_meets_the_gap_of_a_remapping`, `xmem.rs:3175`). THEIRS' own note says keep the
outer guard on Windows; our per-group guard IS that outer guard. The residual decision is the stripes
DEFAULT (1 today) and whether `remapping_in` coverage is complete, both count-first.

---

## 3. THE LOCK ORDER: their calls -> state -> changes versus our proven order

### 3.1 Our proven order (CODE + MEASURED, PB-9)

`docs/contracts/zero-copy.md` PB-9: "mapping changes serialized; lock order acyclic (no VIEWS->GUARDS
while GUARDS->VIEWS). MEASURED lock order. Must-fail: opposite-order deadlock control."

MAX-FREEZE-LOCK-1 section 1 (measured on run 20261129-214227, re-cited to baseline lines).
`[R1]` P1-5(b): the order list is COMPLETED here (the old list omitted VP_STRIPE and the
LOOSE/BUFFERS takes, and wrongly called the free path PHYSICAL-outer).

**Mapping path:** PHYSICAL -> stripes(W) -> {TICKETS, lazy slots(W), RANGES, VIEWS(W)} ->
LOOSE.write / BUFFERS.write (via `title_memory_changed` -> `inplace::title_memory_freeing` ->
`in_place_let_go`) -> VP_STRIPE (only if `VICTORY_GUARD_SHARDED=1`, default 0) -> GUARDS.
Baseline anchors: PHYSICAL `xmem.rs:959`; stripes `watch/mapping.rs:85 LOCKS`, taken in
`title_memory_remapping_in` `watch.rs:6990` AFTER `physical()` (`xmem.rs:2006` then `:2049`); the
per-view notices `title_memory_remapped`/`title_memory_unmapping` call `title_memory_changed`
(`watch.rs:7125`/`:7147`), which takes LOOSE/BUFFERS at `watch.rs:7413`
(`inplace::title_memory_freeing` `inplace.rs:183-194` -> `shadow::in_place_let_go` `:10407`,
LOOSE.write `:10411` then BUFFERS.write `:10421`, sequential) BEFORE `guards()` `watch.rs:7424`;
`lock_vp_all()` `watch.rs:3397` is taken at `:7423` just before GUARDS `:7424`. GUARDS
`watch.rs:3299`; VIEWS `inplace.rs:385`; PAGES `xmem.rs:1009` (read under PHYSICAL,
`holders.rs:32` comment). JOURNAL `watch.rs:541`, via `journal()`/`journal_mut()` `:552-564`
(try-first, then `waited()` counters).

**VP_STRIPE layer** (`watch.rs:3334`, `VICTORY_GUARD_SHARDED` default 0, `guard_sharded()`
`:3346`): order **VP_STRIPE (ascending index) -> GUARDS**; "Nothing takes a stripe with GUARDS
held" (`watch.rs:3328` comment). `lock_vp_all` is taken before GUARDS by mapping (`:7423`) and
free (`:7203`); the VP guard is dropped at the end of that block expression while GUARDS is kept.

**Free path (NOT PHYSICAL-outer):** `title_virtual_free` (`xmem.rs:2698-2742`) and
`XMemFreeDefault` (`:634-663`) call `title_memory_freed` (`:2722` / `:654`) then host
`VirtualFree` (`:2737` / `:655`) with NO PHYSICAL and NO stripes held. The only `physical()` in
`title_virtual_free` (`:2702`) is a temporary inside the default-off `lowprivate::any() &&
refuses_free(&physical(), ...)` condition, dropped before the freed call. `title_memory_freed`
(`watch.rs:7176-7255`) takes GUARDS (`:7204`) under `lock_vp_all()` (`:7203`, the VP_STRIPE layer)
but NO remapping guard; `remap_invalidate` (`:7186`) only bumps REMAP_EPOCH. With
`map_decouple != 0` the D1 walked-first path runs (`:7181-7184`). So the free path's ordering is
"GPU-side note (GUARDS) before the host free", NOT PHYSICAL-outer. This is pre-existing and is
NOT a hazard for 2b/2c/4 (they do not touch the free path).

Known pre-existing inversion (I_Lim, NOT introduced by this port): GUARDS -> lazy slot(R)
(`unguard` -> `lazy::guardable`/`keep_ahead`) versus lazy slot(W) -> safecopy fault -> watch handler ->
GUARDS (MAX-FREEZE-LOCK-1 section 1, "lock pairs that can chain"). A state<->state inversion, latent
deadlock risk, low rank for the freezes. This port must not add to it.

### 3.2 Mapping their names onto ours

| THEIRS | Our closest | Fit |
|---|---|---|
| calls (driver-call serialization, held across state update + driver call for per-address ordering) | PHYSICAL held across each range's metadata + host calls + notices (`change()`); stripes(W) is the per-address READER-exclusion gate, NOT the driver-call serializer | `[R1]` P1-5(a) OVERTURNED claim corrected. Per-address DRIVER ordering ("two calls on one address reach the driver in metadata order") is guaranteed by **PHYSICAL held across the range's metadata update AND its host calls AND its notices**: `change()` (`xmem.rs:2196-2268`, doc "With PHYSICAL and the change of mapping held") does `views.remove`/`shown_mut().forget` (`:2216-2217`), `pool::all` host calls (`:2250`), then `shown_mut().note`/`title_memory_remapped`/`views.insert` (`:2256-2259`), all under the caller's PHYSICAL. Two concurrent calls on one address serialize on PHYSICAL. **Stripes alone do NOT serialize driver calls between concurrent callers**; they exclude READERS per address. Under MAP_DECOUPLE D3 (`map_aliases`, `xmem.rs:1917-1942`) **BOTH PHYSICAL (`:1935`) AND stripes (`:1940`) are taken and released PER RANGE** (`let_the_waiters_in()` `:1931` yields between ranges; comment `:1924-1926` "each range holds its stripes from before its unmap to after its map"). D3 does NOT hold stripes across the whole batch while releasing PHYSICAL per range; it releases BOTH per range, and driver ordering survives because each range's PHYSICAL hold still covers that range's metadata+host+notices. |
| state (metadata queries: uses, changed_pages, page_backing, views) | GUARDS (per-block guard state) + PAGES (page numbers) + VIEWS (inplace view records) | Good. These are inner locks, taken under PHYSICAL/stripes. |
| changes (dirty-page draining, leaf) | JOURNAL (write-watch journal) + shadow CHANGED/CARDED | UNVERIFIED leaf status (section 3.4). |

### 3.3 Where the two orders DIFFER, exactly

1. **One calls lock versus two layers.** `[R1]` P1-5(a): the CONCLUSION stands (do NOT adopt
   invariant 2 with calls=PHYSICAL held across the per-view GUARDS notices), but the MECHANISM the
   old text rested on was OVERTURNED and is corrected here. THEIRS hold `calls` across BOTH the
   state record update and the driver call (invariant 2). If we map calls=PHYSICAL and hold it
   across every per-view GUARDS notice, that is EXACTLY the measured freeze chain B/C
   (MAX-FREEZE-LOCK-1: "mapping call H holds PHYSICAL + write stripes, waits for GUARDS in its
   notices; the title's streaming map call waits for PHYSICAL"). MAP_DECOUPLE was built to CUT that
   chain. **Adopting their invariant 2 with calls=PHYSICAL-held-across-notices re-introduces a
   measured multi-second freeze (K4).**
   What guarantees per-address DRIVER ordering today is **PHYSICAL held across each range's
   metadata + host calls + notices** (`change()` `xmem.rs:2196-2268`), NOT the stripe set. D3
   (`xmem.rs:1917-1942`) keeps that guarantee by releasing PHYSICAL AND stripes together PER RANGE
   (each range's PHYSICAL hold still covers its own metadata+host+notices); it does NOT hold stripes
   across the whole batch. **Stripes alone do NOT serialize driver calls between concurrent
   callers** (every stripes take is under PHYSICAL: `watch.rs:6977-6978` "The caller holds the view
   table, so the ranges cannot change while the stripes are taken"; `scatter` `physical()`
   `xmem.rs:2006` then `remapping_in` `:2049`). Therefore `calls=stripes` is NOT a description of
   today's guarantee; it is a viable ADAPTATION for a FUTURE D2 only, and only under two conditions
   (section 2.4): stripes held across metadata+host, AND the stripe-set-growth retry. Under the
   naive calls=PHYSICAL-across-notices mapping their hierarchy conflicts with our measured stall;
   under D3 (today) and a correctly-disciplined D2 (future) it is compatible. This is the single
   most important conflict in the port.

2. **Fair striped ticket lock versus one plain mutex.** Our stripes are acquired in ASCENDING index
   order (`mapping.rs:136-145`, `trailing_zeros` loop), a fixed global order across up to 64 stripe
   locks. THEIRS' per-run single lock has no cross-lock order. Any port that changes which stripes a
   run takes, or acquires them per-run instead of per-group, MUST preserve ascending acquisition or
   it introduces a stripe<->stripe deadlock (PB-9 must-fail). `remapping_in` takes the union of the
   group's ranges once (`watch.rs:6987-6990`), so today the order is safe.

3. **GUARDS is a spinning unfair mutex with an urgent override, not a plain mutex.** `take_spinning`
   (`watch.rs:3462`) spins before sleeping; `UrgentGuards` (`:3553`, map_decouple>=2) lets urgent
   takers (title map notices, DirectStorage) go first (`:3413-3418`). THEIRS' hierarchy assumes plain
   acquisition. The urgent path reorders WAITERS (scheduling), not lock ORDER, so it does not break
   acyclicity, but a port that adds a new GUARDS taker must decide whether it is urgent; getting this
   wrong re-creates the starvation MAX-FREEZE-LOCK-1 candidate 3 measured.

4. **changes leaf status is not proven here.** THEIRS' `changes` is strictly a leaf. Our JOURNAL is
   taken try-first with wait counters (`watch.rs:552-564`), but whether it is NEVER held across a
   GUARDS take (and GUARDS never held across a JOURNAL take) was not re-verified in this design pass.
   Marked U_Lim / UNKNOWN (section 9). Do not assert "JOURNAL is a leaf" without that grep. The
   port's fix 2 touches LOOSE/BUFFERS, not JOURNAL, so it does not depend on this; a future D2
   "changes split" would.

5. **No calls-while-holding-state edge exists today (verified direction).** `[R1]` P1-5(b): the
   old text wrongly called the free path PHYSICAL-outer. Corrected: the free path
   (`title_virtual_free` `xmem.rs:2698-2742`, `XMemFreeDefault` `:634-663`) is **GUARDS-only, NOT
   PHYSICAL-outer**. It calls `title_memory_freed` (`:2722` / `:654`) then host `VirtualFree`
   (`:2737` / `:655`) with NO PHYSICAL and NO stripes held (the only `physical()` at `:2702` is a
   temporary in the default-off lowprivate refusal check, dropped before the freed call).
   `title_memory_freed` (`watch.rs:7176-7255`) takes GUARDS (`:7204`) under `lock_vp_all()`
   (`:7203`, VP_STRIPE default off) and NO remapping guard. The fault handler `on_write` takes
   GUARDS, then lazy slot(R) and VIEWS(R), never PHYSICAL (sustained). So no thread acquires
   PHYSICAL (calls) while holding GUARDS (state); the port must not add a GUARDS -> PHYSICAL edge
   (e.g. a notice that re-enters xmem). The completed order list (mapping path, VP_STRIPE, free
   path) is in section 3.1 `[R1]`.

### 3.4 Verdict on adopting their hierarchy

Do NOT adopt calls->state->changes as a literal replacement. Our proven order (completed, section
3.1 `[R1]`) is PHYSICAL -> stripes(W) -> {TICKETS, lazy, RANGES, VIEWS} -> LOOSE/BUFFERS (via
`title_memory_changed`) -> VP_STRIPE (default off) -> GUARDS on the mapping path, and GUARDS-only
(NOT PHYSICAL-outer) on the free path. Per-address DRIVER ordering rests on PHYSICAL held across
each range's metadata+host+notices (`change()`), NOT on stripes; stripes are the per-address READER
gate. Their hierarchy is compatible with D3 today and with a future D2 ONLY under the corrected
mapping calls=stripes-across-metadata+host-with-growth-retry, state=GUARDS/PAGES/VIEWS,
changes=JOURNAL (leaf unverified).

`[R1]` P2-4: the old "LOOSE/BUFFERS are leaves in the mapping path" wording is WRONG and is
corrected. They are NOT global leaves: in the mapping path they are taken UNDER PHYSICAL+stripes
(`title_memory_changed` `watch.rs:7413`) before GUARDS; and `copied` is held across `watch::asked`
in refresh paths (`shadow.rs:7348-7352`), so `copied` is not a global leaf either. The portable
fixes (2b, 2c, 4) still add NO new lock-order edge, for the precise reasons the refute sustained:
2b changes RwLock mode at READ-ONLY caller sites only, and (i) `window_use`'s `copied` scope
(`shadow.rs:5909-5920`) is leaf-only (it does NOT call `watch::asked` or take LOOSE back), (ii)
`spans`/`stale_pages` take BUFFERS then LOOSE sequentially and `in_place_let_go` takes LOOSE then
BUFFERS sequentially (orders preserved), (iii) the mapping-path LOOSE/BUFFERS takes
(`in_place_let_go`) stay WRITE and keep their position before GUARDS. 2c keeps the existing
write-side removal order; 4 is crash-reporter only (no live lock). A deadlock introduced by a port
is worse than the contention it removes; the must-fail opposite-order control (PB-9) is mandatory
for any fix that touches acquisition order (none of 2b/2c/4 does; a future D2 or stripes default
change does).

---

## 4. Fix 3 specifically: parallel ops, stripes, and MAP_DECOUPLE

### 4.1 Does our Windows path run ops in parallel? YES (CODE, verified)

`xmem.rs:2196 change(physical, ops)` builds the op list, then `:2250 let done = pool::all(ops)`.
`pool` mod `:2277-2394`: `Batch.work` `:2294-2306` lets each worker claim ops via
`next.fetch_add`; `pool()` `:2314-2325` spawns `(1..asked_threads().unwrap_or(WIDE).max(side_by_side()))`
threads named "mapping {i}" (`:2319-2322`); `VICTORY_MAP_THREADS` launch_var default "8" (`:2058`),
"1: the caller alone". `pool::all` `:2353-2393` runs ops inline if <3, else distributes to the pool
and the caller works too, waiting on `over` condvar. So a group of up to GROUP=64 pages (`:2056`) is
mapped/unmapped by up to 8 threads CONCURRENTLY, under ONE `title_memory_remapping_in` guard taken by
the caller before `change()` (`:1989` scatter, `:2049` scatter, `:1940/1949` map_aliases).

THEIRS' note ("keep the single outer guard on non-Linux/Windows paths where pool threads run ops in
parallel") applies EXACTLY here. Our per-group guard is that outer guard. Splitting it per contiguous
run inside a parallel group would expose a half-changed group to a reader (MEM-A14 replacement
atomicity, WT-A14 SILENT wait bound). Ruling `[R1]` P2-2: their per-run scoping is NOT APPLICABLE
**under the PARALLEL default** (`VICTORY_MAP_THREADS=8`, `xmem.rs:2058`; `pool::all` distributes a
group to up to 8 threads, `:2353-2393`). With `VICTORY_MAP_THREADS=1` ("the caller alone",
`xmem.rs:2058-2062`; the freeze runs' config, MAX-FREEZE-LOCK-1 env) ops run SEQUENTIALLY, and
THEIRS' per-run split IS per-address applicable (no concurrent run inside the group to expose). The
PRACTICAL ruling stands regardless: use stripes>1, which already gives reader concurrency without
breaking group atomicity, rather than porting the per-run split. Our per-group + stripes form is the
correct equivalent and is ALREADY BUILT. The blanket "NOT APPLICABLE on Windows" is scoped to the
parallel default, not to every config.

### 4.2 Relation to MAP_DECOUPLE=3 (the shipped freeze fix)

MAP_DECOUPLE (`perf.rs:1443-1461`, baseline default 0; the corrected release defaults it ON in the
exe per the board's user decision) decouples mapping calls and frees from the GUARDS lock and the
PHYSICAL views lock:
- level 1: free walk finds its end before GUARDS (D1); CopyPageMappings takes PHYSICAL one range at a
  time (D3).
- level 2: urgent GUARDS takers (D4).
- level 3: a write fault on a lone guarded block changes protection after letting go of GUARDS
  (guard_lock_split path) + opening waits sleep after 20 ms.

It does NOT touch the MAPPING stripes lock. THEIRS' fix 3 targets MAPPING READER stalls
(`texback::Target::new` waiting for a multi-run write guard). Our MAPPING reader stall is addressed by
stripes + `remapping_in` + `reading_range` (default stripes=1 = global). **The two are complementary,
not redundant:** MAP_DECOUPLE cuts the PHYSICAL-held-across-GUARDS-notices chain (the title's map-call
stall, freezes B/C/D); stripes cut the MAPPING-reader stall (in-place reads waiting for a remap).
With MAP_DECOUPLE=3 shipped, the residual reader wait is what stripes>1 would address. Neither makes
the other unnecessary. Note the board's ZEROCOPY-W4A-3 refute P1-A: a free/remap hook waiting inside
the MAPPING write lock while the relay's texback::land needs MAPPING read = deadlock; that is a
lock-ORDER hazard in a different design (S4), and it is why any MAPPING change must keep the
stripes(R) -> TICKETS -> GUARDS order consistent with the mapping path (MAX-FREEZE-LOCK-1 section 1:
"same order, no cycle").

### 4.3 What is actually left to decide for fix 3

Not a mechanism port. Two defaults, count-first:
- `VICTORY_MAPPING_STRIPES` default 1 -> >1 (the board shows =4 and =16 used in freeze runs;
  MAX-HOLDER-1 measured mapping-lock waits 0.05-0.06 ms/frame in windows A/B with stripes=16, i.e.
  the stripe lock was NOT the freeze root; PHYSICAL/GUARDS were). So stripes>1 is not a freeze fix;
  its prize is reader concurrency during streaming, unmeasured at the shop.
- `entry_burst` default 0 -> 2 for the LOOSE writer-side creation (fix 2a analog), unmeasured at shop.
Both are existing switches; the count stage (section 5) reads their wait counters before any default
change. A default change that alters title-visible wait timing (WT-A14 SILENT) needs sign-off.

---

## 5. COUNT-ONLY stage first (does the contention they measured exist here at all?)

### 5.1 The premise is NOT established here, and hold time is not wait time

THEIRS' fix 1/2/3 deltas (-7.57 Um::state, -6.51 LOOSE, -2.34 BUFFERS, -2.07 MAPPING ms/frame) are
THEIRS on Linux/RADV, Series S city h20, 6 translation threads. Never a prize on our bar.

The other contributor's figure (vice-tay-research-message.md:120, THEIRS, a different Windows line,
walking scene): "Exclusive guard-lock time: only ~0.3 ms per frame, so fault waits come from CPU
saturation, not lock holding." That is exclusive HOLD time, not WAIT time. Our own MEASURED figures
are different quantities and different spots:
- `watch.rs:3451-3457` (take_spinning doc, run 082858, VICTORY_GUARD_LOCK_PROFILE): GUARDS held
  6 ms/frame in all, ~1,100 takes of 5-20 us, but takers WAITED 44-53 ms/frame. The wait was the
  sleep/wake latency, not the hold. take_spinning was built for exactly this.
- MAX-HOLDER-1: freeze seconds with guards' lock 72-111 ms/frame waits, mapping lock 9.1 ms/frame;
  at the dump, GUARDS held 0 ms and no wait >500 ms; root candidate 5 = world-entry MakeResident +
  mapped-fence burst under RAM pressure, NOT a lock root.
- MAX-FREEZE-LOCK-1: with stripes=16, mapping lock 0.05-0.06 ms/frame; the freeze root was
  PHYSICAL held across GUARDS notices and a slow GUARDS holder (free walk / kernel unmap batch).

So a 0.3 ms HOLD figure does not refute a contention premise; a lock held briefly can still convoy
waiters (the wake-latency mechanism above). The count must measure WAITS (events/frame, ms
waited/frame) per lock at OUR shop spot, and separate hold from wait. The premise may still fail here
(CPU saturation, MakeResident burst), but only a wait count at the shop settles it.

### 5.2 Shop spot and run discipline

Canonical bar: shop front (-2029.14, -5326.99, 5.98, 0), noon, 256 lists, save data-9376
(memory: measurement-spot-shop-front). NOT the road spot. Matched draws, gameplay camera held
(PROJECT.md measuring). One launch, live ABAB if a behaviour arm is ever added; the COUNT stage is
count-only, no behaviour change, so one phase suffices. `[R1]` P1-4: that one phase is built in the
SHIPPING feature set (diagnostics OFF, section 5.4), so it measures the judged configuration; the
ungated GUARDS/MAPPING/PHYSICAL frame lines give the cross-check in the same launch (section 5.3).
Builds through tools\lock; no cargo during a measured run; recorder on; stop when answered. The count
stage is a candidate for the existing count-batch worktree discipline (board: STEP1-COUNT-BY-BLOCK),
not a new exe per small change.

### 5.3 Read the EXISTING counters first (zero build)

These already exist in `8c2ad1e` and answer much of the premise without new code:
- GUARDS: TWO separate counters. `[R1]` P1-4 premise correction (CODE, verified): the frame line
  `watch.rs:5949` "guards' lock per frame, all threads: N takes waited X ms" comes from
  `guard_lock_line` (`:5942`) reading `SPLIT_STATS` (`:5455`), fed by `split_note(SPLIT_WAITS, ...)`
  (`:5460`) which `guards()` calls UNCONDITIONALLY (`:3427`, and `:3438` in the lock_profile
  branch); `guard_lock_line` is called UNCONDITIONALLY at `host.rs:16673`. **This counter and its
  frame line are NOT diagnostics-gated, so they survive in the shipping (diagnostics-OFF) build.**
  The SECOND counter `WAITS[3]` (`watch.rs:570`, via `waited(3, ...)` `:3425/3436`) and its
  `lock_waits` line (`:588-599`, called `copystat.rs:1420`) ARE `#[cfg(feature = "diagnostics")]`
  (`waited` is a pass-through when off, `:582-585`). The old design text conflated the two; the
  cross-check the count needs (the `:5949` waits line) is the UNGATED one. Also `submitwait::note`
  `:3428`; `guards_timed` `:3029`.
- JOURNAL: `WAITS[1]` read, `WAITS[2]` write (`watch.rs:556/563`); ASKING `WAITS[0]`.
- MAPPING stripes: `mapping.rs:6 WAITS`, `take_waits` `:15`, frame line "mapping lock:" (MAX-FREEZE-LOCK
  cites it); `ChangeWaiting` `watch.rs:6925-6948` (map_first on) counts remap waits >=50 us.
- PHYSICAL: `Costed` (xmem.rs, M columns: calls, pages, ms total, longest, lock-wait sum, alias/unmap/
  map/commit ms); `PHYSICAL_WAITERS` `:964`.
- holders: `VICTORY_FREEZE_HOLDER=1` (`holders.rs:152`), long_waits/take_got, per-lock holder+waiter
  with file:line and thread; covers Views/Mapping/Guards/Pages/Opening.
- entry_burst: `note_window(made, waited_us)` (`shadow.rs:11194/11204`) ticket waits.

If these show GUARDS/MAPPING/PHYSICAL waits at the shop below the noise floor (~0.8-1.2 ms,
PROJECT.md A/B harness), the fix 1 D2 / fix 3 stripes-default premise fails here and the area closes
(I_Lim, cost verdict, not impossibility).

### 5.4 The NEW counter (one commit, default off, byte-identical)

LOOSE and BUFFERS have NO per-lock wait counters today (CODE: no `waited()` hook at
`shadow.rs:11068/11074/10291/10351`; only entry_burst ticket waits exist). Add, behind
`VICTORY_TABLE_WAIT_COUNT` (launch, default 0 = off, byte-identical old path, the `holders.rs ON`
relaxed-load gate pattern `holders.rs:135/149-158`; NOT a cargo feature, so it works in the shipping
diagnostics-OFF build):
- Per-lock wait EVENTS and ns WAITED for LOOSE.read, LOOSE.write, BUFFERS.read, BUFFERS.write, at the
  acquisition sites, tagged by caller site (`#[track_caller]`) and thread class (thin worker / submit
  / title / mapping pool / diagnostics). Reuse the `waited()` pattern (`watch.rs:573-580`): try-first,
  count only when the fast path fails (so the off arm and the uncontended arm cost one relaxed load).
- `[R1]` P1-3 **attribute wait to HOLDER CLASS, not just waiter site.** The waiter-site tag tells who
  WAITS, not who HOLDS; total wait can be dominated by the heavy creator under LOOSE.write (window
  creation `place_for`/`OpenExistingHeapFromAddress`, `new_window`/`shared_buffer`, card buffer,
  `shadow.rs:11074-11158`), which 2b does NOT remove (entry_burst=2 is that lever). Holder classes:
  `creator` (loose() slow path), `sweep` (`let_go_idle` `:5943`), `in_place` (`in_place_let_go`
  `:10407`), `mutate` (register/unregister/copy via `buffers()`), `readonly` (the 8 read-only sites),
  `read_fast` (loose() read fast path `:11068`), `other`. Mechanism: a per-lock holder-class register
  (a relaxed atomic class mask, or a LEAF table in the `holders.rs` style: taken under nothing, takes
  nothing, `holders.rs:11-13`) set on acquisition / cleared on release when ON; a waiter whose try
  fails samples the current holder class(es) and credits its wait ns to the LONGEST-HELD holder class
  at failure (event counts per waiter-class x holder-class pair). An unattributable wait is counted
  as `unknown`, never dropped. The register adds NO lock-order edge (it is a leaf; the holder takes it
  under LOOSE/BUFFERS, the waiter takes it before acquiring LOOSE/BUFFERS, so LOOSE->register is
  acyclic). Named must-fails: `creator_held_wait_does_not_greenlight_2b`,
  `readonly_held_wait_gates_2b`, `unknown_holder_class_is_counted` (section 6.7).
- A separate count of `BUFFERS_CHANGED` bumps attributable to read-only callers vs real mutations, to
  size the FOUND-cache invalidation storm (the BUFFERS lever in 2b). `[R1]` P1-4: tag each bump site
  diagnostics-only (`extent` `:10375`) vs always-on (`near` `:12048`); in shipping only `near`
  contributes (and `near` is device-removed-gated, rare).
- One frame line: "table waits per frame: LOOSE r N/X ms w N/X ms, BUFFERS r N/X ms w N/X ms, by
  thread class AND holder class ...; BUFFERS_CHANGED bumps read-only N vs mutating N". Print hold
  time separately, OFF the hot read path (loose() fast path) or behind the same switch, so hold vs
  wait is never conflated again.

`[R1]` P1-4 **the count measures the SHIPPING configuration.** Shipping feature set = diagnostics
OFF (CODE: `RELEASE-0.4.5-exp4.md:103` "cargo build --release -p victory -p mangrove", no
`--features`; `victory-gpu/Cargo.toml:23-25` `diagnostics = []` non-default). So the 5
diagnostics-only read-only sites (`windows` `:5880`, `window_use` `:5904`, `memory` `:6117`,
`extent` `:10375`, `window_cover` `:10837`) do NOT run in the judged exe; the always-on read-only
sites are `stale_pages` `:2363` (upcheck-gated), `spans` `:10443` (inplace-census-level-gated), `near`
`:12048` (device-removed-gated, rare). The GUARDS/MAPPING/PHYSICAL wait cross-check is available
WITHOUT diagnostics (section 5.3 `[R1]`: `guard_lock_line` `:5949` ungated, `mapping.rs take_waits`
`:15` ungated, PHYSICAL `Costed` ungated). Therefore: **build the count exe in the SHIPPING feature
set (diagnostics OFF) + `VICTORY_TABLE_WAIT_COUNT=1`.** It measures the always-on sites and the
creator/sweep waits in the true shipping config, and the ungated GUARDS/MAPPING/PHYSICAL frame lines
give the cross-check in the SAME exe. No diagnostics-ON phase is needed for the shipping decider, so
the bias P1-4 fears (diagnostics turning ON the very read-only .write sites 2b targets) does not
arise. The counter still TAGS every caller site diagnostics-only vs always-on; if a diagnostics-ON
exe is ever run for extra context, its diagnostics-only share is reported separately and MUST NOT
key the shipping decider. In shipping the 2b surface is 3 event/level-gated sites; if the count shows
them quiet, 2b closes for shipping (I_Lim cost verdict, K1).

`[R1]` P2-5 **try-first perturbation, stated.** The ON arm replaces a plain `.read()`/`.write()` with
try-first then a blocking fallback; under contention a failed try precedes the blocking take and can
shift convoy dynamics slightly versus the plain path. The measured waits are therefore the TRY-FIRST
path's waits, not necessarily the plain path's; the OFF arm is byte-identical (one relaxed load). The
decider treats the count as an ESTIMATE of plain-path wait, not exact; the synthetic positive control
(a) calibrates that the counter sees the convoy. Hold-time printing adds a timestamp pair per critical
section: keep it off the hot read path or behind the switch.

Positive controls (a zero without one proves nothing, CONDUCTOR):
- (a) Synthetic contention arm: a test hook lets N threads hammer LOOSE.write while one reads; the
  counter MUST report non-zero waits AND attribute them to the hammering holder class. Proves the
  counter is not blind to the convoy it fears. Runs as a unit test, independent of the cargo feature
  set.
- (b) Off arm: prints zeros, byte-identical behaviour (no lock-mode change, no generation change).
- (c) Cross-check: in the SHIPPING count exe, read the new LOOSE/BUFFERS waits beside the UNGATED
  GUARDS (`guard_lock_line` `:5949`) / MAPPING (`take_waits`) / PHYSICAL (`Costed`) counters in the
  same launch; if the new LOOSE/BUFFERS waits are large while GUARDS/MAPPING are quiet, the premise is
  table-specific; if all are quiet and the frame is slow, the lever is CPU saturation / MakeResident
  (vice-tay hypothesis, MAX-HOLDER candidate 5), not these locks.

Build decider `[R1]` P1-3/P1-4 (keys ONLY on removable, holder-class-attributed wait in the SHIPPING
config; not on total wait, not on hold, not on THEIRS' deltas):
- **2b**: build only if the wait attributable to `readonly` WRITE holders (shipping always-on sites)
  PLUS the FOUND-invalidation bump count exceeds the noise floor (~0.8-1.2 ms). TOTAL LOOSE/BUFFERS
  wait is reported but NEVER keys 2b (a creator-held 3 ms with a 0.1 ms readonly share MUST close 2b).
- **2c**: build only if the `sweep`-holder (idle-scan-under-write) attributable wait exceeds the floor.
- **entry_burst** (existing switch, default 0): decide on `creator`-held wait. Separate decision, NOT
  built from this document.
- Otherwise close the area ("nothing above the noise floor"), per the DESC-TABLE-HOOK-REVISION
  discipline. Interpret every share against the SHIPPING feature set (diagnostics OFF).
- Fix 1 D2 / fix 3 stripes default: decide on the EXISTING GUARDS/MAPPING/PHYSICAL wait counters at
  the shop, not on the new table counters. Separate decision, separate refute.
- No behaviour arm builds from this document. The count stage is genuinely count-only.

---

## 6. MUST-FAIL controls (a port that cannot reproduce their bugs cannot claim to have avoided them)

### 6.1 Fix 2b (read-only .write -> .read)
- `read_only_caller_never_mutates`: inject a mutation attempt through a converted caller (e.g. a
  register() routed through the .read() path) and assert it does NOT change the map (the wrong
  conversion MUST FAIL). Positive control: a real register() under buffers() still mutates and bumps
  BUFFERS_CHANGED.
- `extent_does_not_invalidate_found`: remember a FOUND entry, call extent()/near() under the new path,
  assert the entry survives (generation unchanged). MUST FAIL if the port keeps the BUFFERS_CHANGED
  bump on a read-only caller. Positive control: a real unregister() invalidates it.
- `window_use_readers_share`: two threads call window_use() concurrently under .read(); assert no
  deadlock and consistent sums (copied leaf taken under LOOSE.read). MUST FAIL if copied ever takes
  LOOSE back (new order edge).

### 6.2 Fix 2c (pre-check under read) + THEIRS' Bug B reproduced here
- `let_go_idle_reverifies_after_handout` (THEIRS' Bug B analog, INJECTED): thread A scans under
  .read(), finds W idle (strong_count==1); between A's read-drop and write-acquire, thread B calls
  loose() and takes a clone (strong_count->2); A takes .write(). The port MUST re-verify
  strong_count==1 and KEEP W. The blind-remove variant MUST FAIL (a list still holds W; assert W is
  still in the table and its bytes readable). This is the Q-page 1->0-then-blind-0->1 race translated
  to our handout race.
- `in_place_let_go_rescans_under_write` (INJECTED): pre-check under .read() finds an overlapping
  in-place entry; between drop and write, place_for publishes a NEW window over the range; the port
  MUST re-scan under .write() and remove the current entry, not the stale key. Blind-remove of the
  pre-checked key MUST FAIL.
- `let_go_idle_empty_returns_without_write`: an empty/idle-free table must return under .read() only;
  assert LOOSE.write was never taken (a write take on the empty path MUST FAIL the optimization).
- `let_go_idle_over_budget_reverifies_after_handout` (`[R1]` P2-1, INJECTED): the table is over
  `window_budget_mb`; thread A's read-precheck selects an over-budget candidate W (strong_count==1);
  between A's read-drop and write-acquire, thread B takes a clone of W (strong_count->2) AND another
  window is let go, changing `total`. Under the re-acquired write the port MUST re-verify W
  (strong_count==1 AND references==1) and RECOMPUTE `total - most` before removing. The
  blind-remove-with-stale-budget variant MUST FAIL (W is removed while a list holds it, or the
  excess math removes a now-held window). Positive control: with no handout and a stable total the
  over-budget path still removes the least-recently-used excess exactly as today.
- `loose_ticketed_recheck_still_holds`: inject a let_go_idle / a second maker between drop(map) and
  re-acquire in loose_ticketed; assert the re-check at :11215 prevents publishing a stale window over
  a newer one. Blind-publish MUST FAIL. (Pins that the existing discipline is not regressed.)

### 6.3 THEIRS' Bug A reproduced here (alignment), for any batched per-block count
We have no CARD_USERS today, so Bug A is not live. It becomes live if D2 batched notices or any
future per-block refcount merges ranges. The control is written NOW so such a port cannot claim
safety without it:
- `batched_notice_counts_boundary_block_twice` (INJECTED, PB-5 fixture): two overlapping windows,
  start 128 B before a 64 KiB boundary, len 3*64KiB+256 (five containing pages). A batched
  forget/open over the merged range MUST decrement/increment the shared boundary block TWICE (once
  per overlapping window chunk), matching the page-by-page path. The merged-range-counts-once variant
  MUST FAIL (per-block state uneven against per-page unplaced). Preserve exact 64 KiB chunking from
  start; fold (block, count) pairs under at most one lock acquisition.
- `mapping_ranges_bit_or_is_idempotent`: MappingRanges::add over overlapping ranges sets each stripe
  bit once (no count); assert the stripe set equals the union, not a sum. (Pins that the stripe layer
  is NOT where Bug A lives.)
- `map_alias_coalesced_keeps_per_page_records`: runs_group_consecutive_pages_of_one_allocation
  (xmem.rs:3712) and map_aliases_coalesces (:3531) must still pass; a merged host view call must not
  drop a per-page shown/forget record.

### 6.4 THEIRS' Bug B 0->1 visibility, for any lock-free fast path
- `map_kept_publishes_before_visible` (INJECTED): if map_first/map_kept ever peeks without PHYSICAL,
  inject a peek between shown_mut().note and physical.views.insert; the fast path MUST NOT keep a
  page in place whose view record is unpublished. Today both are under PHYSICAL (:2256-2259), so the
  race is absent; the test pins that a port never moves the publish after the visible flag. The
  blind-keep variant MUST FAIL (a kept page with no view = our analog of their GPUVM fault: a draw
  reads an unmapped GPU VA).
- `fast_peek_detects_inflight_remap` (INJECTED, their State::aliasing analog): a try-peek reader
  (reading_range_now / others_hold) overlapping an in-flight remap range MUST synchronize and re-check
  (CHANGES epoch / again_after_change), not trust stale VIEWS. A peek that skips the overlap check
  MUST FAIL.

### 6.5 Fix 3 / stripes / lock order (PB-9)
- `opposite_order_deadlock_control` (PB-9 must-fail): two threads acquire stripes in DESCENDING vs
  ASCENDING index; the ascending take() (mapping.rs:136-145) MUST be deadlock-free; an injected
  descending acquire MUST be detected (watchdog). Any port changing stripe acquisition order runs
  this.
- `a_read_in_place_never_meets_the_gap_of_a_remapping` (xmem.rs:3175, EXISTING): must still pass with
  per-group guards. INJECT a per-run guard split INSIDE a parallel pool group; a reader MUST see the
  gap (the naive Windows port MUST FAIL). This is the control that proves their fix 3 is not
  applicable naively here.
- `mapping_no_pages_changes_nothing` (xmem.rs:3594), `every_decouple_level_maps_the_same` (:3395),
  `map_first_keeps_pages_in_place_and_maps_the_same_without_a_lost_write` (:3435): existing, must
  still pass at every decouple level and stripes count.

### 6.6 Fix 4 (breakpoint args)
- `breakpoint_probe_refuses_unreadable` (STATIC case): rcx/rdx/r8/r9 pointing at PAGE_GUARD,
  PAGE_NOACCESS, MEM_RESERVE, MEM_FREE, non-canonical (VirtualQuery n==0) => no read, no fault,
  report says nothing readable. MUST FAIL if the probe reads without the VirtualQuery state/protect
  check (reuse memory_at's QUERY logic `:725-755`, NOT its `module_of` call `:756`).
- `breakpoint_probe_survives_free_between_query_and_read` (`[R1]` P1-1, INJECTED TOCTOU): the probe
  VirtualQuerys a committed READWRITE region holding a string; between the query and the read another
  thread `VirtualFree`/decommits it. The probe MUST read through a FAULT-PROOF kernel read
  (`ReadProcessMemory(GetCurrentProcess(), ...)`) that returns failure, and print nothing readable,
  WITHOUT faulting inside the handler. The raw-dereference variant MUST FAIL: a nested
  ACCESS_VIOLATION re-enters the VEH (AV is in FATAL `crash.rs:128-135`), turning a recoverable
  assert into recursion/abort. Positive control: a stable committed string still prints. (This is
  the race the STATIC `refuses_unreadable` does NOT cover.)
- `breakpoint_probe_never_takes_loader_lock` (`[R1]` P1-2): the probe MUST NOT call
  `module_of`/`GetModuleHandleExW`/`GetModuleFileNameW` (`crash.rs:699-718`), which take the loader
  lock; a breakpoint inside a loader call would deadlock. MUST FAIL if the probe calls `module_of`.
  (The EXISTING report's `locate()`/unwind `:586/611` already use `module_of`; that is pre-existing,
  out of scope, and the probe adds no NEW loader-lock take.)
- `breakpoint_probe_enumerates_readable_set` (`[R1]` P1-2): readable = PAGE_READONLY / READWRITE /
  WRITECOPY / EXECUTE_READ / EXECUTE_READWRITE / EXECUTE_WRITECOPY; exclude PAGE_NOACCESS, PAGE_GUARD,
  pure PAGE_EXECUTE, and non-canonical. MUST FAIL if a read-capable protection is skipped or an
  unreadable one is read (a partial list that omits e.g. EXECUTE_READWRITE is the bug).
- `breakpoint_probe_clamps_to_region`: a string longer than the remaining RegionSize => clamp to
  region end (`RegionSize - (addr - BaseAddress)`), cap 256, fixed stack buffer; MUST FAIL if it
  reads past the region or allocates unboundedly.
- `breakpoint_probe_prints_ascii_and_utf16`: positive control: a committed >=4-char ASCII string in
  rcx and a UTF-16LE string in rdx MUST appear in the report; a <4-char or non-printable run MUST NOT.
  Embedded NUL terminates. MUST FAIL if the probe prints garbage or skips a valid string.
- `breakpoint_probe_redacts_user_paths` (`[R1]` P2-3): a string containing a user-profile path
  pattern (e.g. `<drive>:\Users\<name>` or `\Documents and Settings\<name>`) MUST be redacted before
  printing (crash logs are sometimes posted). MUST FAIL if the raw user path is printed. No new leak
  class versus the existing report (`thrown`/`title_output` already print game strings).

### 6.7 Count stage holder-class attribution and feature set (`[R1]` P1-3/P1-4)
- `creator_held_wait_does_not_greenlight_2b` (INJECTED): one creator holds LOOSE.write across a
  simulated slow window make (test hook), N read-only callers take write and wait; the counter MUST
  credit >=90% of the wait ns to holder class `creator`, and the decider (a pure function of the
  per-class sums) MUST return "do NOT build 2b" when the `readonly`-attributable wait is below the
  floor even though TOTAL wait is above it. The total-wait decider variant MUST FAIL.
- `readonly_held_wait_gates_2b` (positive control): read-only sites hold WRITE (simulated) while
  others wait; the counter MUST credit the wait to `readonly`, and the decider MUST return "build 2b"
  when that share exceeds the floor.
- `unknown_holder_class_is_counted`: a wait whose holder cannot be sampled MUST be counted as
  `unknown`, never silently dropped (a zero with no unknown bucket proves nothing).
- `shipping_count_excludes_diagnostics_only_sites`: in the diagnostics-OFF count build the
  diagnostics-only site classes (`windows`/`window_use`/`memory`/`window_cover`/`extent`) MUST report
  zero takes (compiled out); only always-on sites (`stale_pages`/`spans`/`near`) contribute to the
  shipping read-only share. A build that lets a diagnostics-only site key the shipping decider MUST
  FAIL.
- `guards_cross_check_present_in_shipping`: the synthetic GUARDS contention arm MUST make
  `guard_lock_line` (`watch.rs:5949`) report non-zero waits in the diagnostics-OFF count exe (proves
  the cross-check survives shipping, section 5.3 `[R1]`).

---

## 7. Fix 4 assessed separately (diagnostic, independent, low risk)

Our crash reporter (`victory-loader/src/crash.rs`) ALREADY:
- reports EXCEPTION_BREAKPOINT first-chance (FATAL :128-135, handler :469-480) and unhandled
  (:487-490); titles assert with int3 (header :5).
- dumps all GPRs including rcx/rdx/r8/r9 as HEX (:588-609).
- has the VirtualQuery safety helper `memory_at` (:725-760): MEM_COMMIT, protection, PAGE_GUARD/
  NOACCESS, MEM_RESERVE/FREE, module naming. Used today only for the ACCESS_VIOLATION fault address.
- decodes C++ throws (`thrown` :518-549) and instruction bytes (:499-506).
- keeps the title's last debug output (:85-109) and appends to the crash log (:73-83).

It does NOT probe the four argument registers as strings on a breakpoint. THEIRS' fix 4 is exactly
that addition. Concrete change (independent of fixes 1-3, no live lock, diagnostic only):
- A `breakpoint_args(context) -> String` helper called in `report` (:553) when
  `code == EXCEPTION_BREAKPOINT`. For each of rcx/rdx/r8/r9:
  1. VirtualQuery for the STATE/PROTECT check and the length clamp ONLY (reuse `memory_at`'s query
     logic `crash.rs:725-755`, NOT its `module_of` call `:756`). Require MEM_COMMIT and a protection
     in the explicit read-capable set {PAGE_READONLY, READWRITE, WRITECOPY, EXECUTE_READ,
     EXECUTE_READWRITE, EXECUTE_WRITECOPY}; exclude PAGE_NOACCESS, PAGE_GUARD, pure PAGE_EXECUTE, and
     non-canonical (VirtualQuery n==0). Clamp the length to `RegionSize - (addr - BaseAddress)`,
     capped at 256, into a FIXED stack buffer (no unbounded allocation).
  2. `[R1]` P1-1: read the bytes through a FAULT-PROOF kernel read,
     `ReadProcessMemory(GetCurrentProcess(), addr, buf, n, &got)` (or `NtReadVirtualMemory`), which
     probes in the kernel and RETURNS FAILURE instead of raising on a region freed/decommitted/
     reprotected between the query and the read. **NEVER dereference the raw register pointer.**
     VirtualQuery-then-raw-read is TOCTOU: a concurrent streaming free faults INSIDE the handler,
     re-entering the VEH (AV is in FATAL `:128-135`). This is the in-tree pattern already used for
     exactly this reason: `safecopy.rs:1-12` ("copies went through the kernel ... which reports a
     missing page instead of faulting"), `safecopy.rs:665`, `host.rs:16190-16200`, and in
     victory-loader `teleport/gameplay.rs:78-84`. The kernel read is COLD-path here (4 registers x
     <=256 bytes once per breakpoint), so safecopy's hot-path reason for avoiding it (39 ms/frame at
     ~35,000 calls, `safecopy.rs:6-7`) does not apply. Treat FALSE / short read as "nothing readable".
  3. Scan the fetched bytes for printable ASCII (>=4 chars up to NUL) or UTF-16LE; append readable
     strings to the report; print nothing for unreadable/short. `[R1]` P2-3: redact user-profile path
     patterns before printing (section 6.6 `breakpoint_probe_redacts_user_paths`).
- Safety `[R1]` P1-2: the probe runs in the exception handler on the faulting thread; it must not
  allocate unboundedly, must take NO live lock and NO loader lock. It calls only VirtualQuery +
  ReadProcessMemory + GetCurrentProcess (kernel calls; no `module_of`, no our-lock). The SAID
  `try_lock` pattern (`:104-108`) is the model for never blocking. Do NOT copy `instruction_bytes`'s
  raw-dereference (`:499-506`, safe only under its caller guarantee that the CPU fetched the
  instruction page) for arbitrary register pointers; the probe uses the fault-proof read instead.
  The `unwind_into` stack-bound discipline (`:651`) remains the precedent for bounded work.
- No switch needed for correctness (diagnostic, off the hot path), but per the standing rule every
  change is behind a switch default off byte-identical: gate the probe behind
  `VICTORY_CRASH_BREAKPOINT_ARGS` (launch, default 0) so the old report is byte-identical when off.
  It changes no title-visible behaviour (the report is ours), so no WT-A14 sign-off is needed; it is
  a host diagnostic.

Ruling: PORTABLE, low risk, independent. Can build before/after the count stage; it does not depend
on the contention premise. Its must-fails are section 6.6.

---

## 8. KILL SEQUENCES and refutation, classified

Each kill is a cost/risk or correctness verdict (I_Lim) or an unknown (U_Lim). NONE is H_Lim. PB-13
(GPU DMA bypasses the CPU dirty bit) remains the only H_Lim and is untouched by this port.

- K1 (premise fails): the count at the shop shows LOOSE/BUFFERS ms WAITED/frame below the noise floor
  (~0.8-1.2 ms) and the read-only-write share trivial => fix 2b/2c prize absent here. Close the area.
  **I_Lim** (our choice not to spend a build cycle; the optimization is possible, just not worth it
  here). Refutes: "their -6.51/-2.34 ms transfers". Does NOT declare it impossible.
- K2 (wrong root): the count shows GUARDS/MAPPING waits quiet but the frame slow, with the submit
  thread in MakeResident/mapped-fence/first-fill (MAX-HOLDER candidate 5) or CPU saturation
  (vice-tay hypothesis) => fix 1 D2 / fix 3 stripes prize absent; the lever is elsewhere. Close this
  port. **I_Lim**. Refutes the contention premise, not the mechanism's correctness.
- K3 (Bug B analog introduced): a ported read-precheck blind-removes a handed-out window
  (let_go_idle) or blind-publishes a stale window (loose_ticketed) and section 6.2 catches it =>
  revert to write-across-scan (the current code). **I_Lim** (the optimization is achievable only with
  an exact write-side re-verify; without it, it loses data). Refutes a naive 2c.
- K4 (freeze chain re-introduced): adopting their invariant 2 with calls=PHYSICAL HELD ACROSS the
  GUARDS notices re-creates the measured B/C freeze (MAX-FREEZE-LOCK-1) => DO NOT BUILD that mapping.
  `[R1]` P1-5(a): per-address driver ordering today rests on PHYSICAL held across each range's
  metadata+host+notices (`change()`), which D3 keeps PER RANGE (releasing PHYSICAL AND stripes
  together per range). A future D2 may map calls=stripes ONLY with stripes across metadata+host AND
  the stripe-set-growth retry (section 2.4); stripes alone do NOT serialize driver calls. **I_Lim**
  (a design choice conflicts with a measured stall; the hierarchy is adoptable only under the
  corrected discipline). Refutes a literal hierarchy port.
- K5 (group atomicity broken): a per-run MAPPING guard split inside a parallel pool group lets a
  reader see the gap (test xmem.rs:3175, section 6.5) => NOT APPLICABLE on Windows as written.
  **I_Lim** (THEIRS' own note agrees; our per-group form is the correct equivalent). Refutes a naive
  fix 3 port.
- K6 (deadlock introduced): a stripe acquisition order change or a new GUARDS->PHYSICAL edge trips
  the PB-9 opposite-order control => revert. **I_Lim**. A deadlock introduced by a port is worse than
  the contention it removes.
- K7 (Bug A introduced by a future batched count): a D2 batched notice merges a boundary block count
  once instead of twice (section 6.3) => per-block state uneven, lost guard/alias tracking => reject
  the merged-range count; fold (block, count) pairs. **I_Lim**. Not live today (no CARD_USERS).
- K8 (fix 4 probe faults or deadlocks): `[R1]` P1-1/P1-2. The probe dereferences an unreadable
  register (static), OR dereferences after a query that a concurrent free invalidated (TOCTOU), and
  faults inside the handler => nested AV re-enters the VEH (FATAL `:128-135`) => reject; use the
  fault-proof kernel read. OR the probe calls `module_of` (loader lock) and deadlocks on a breakpoint
  inside a loader call => reject; query-only, no `module_of`. OR the readable-protection list is
  partial and skips a read-capable page / reads an unreadable one => reject; enumerate the set.
  Section 6.6 must-fails. **I_Lim**, low risk, independent.
- K9 (count keys on non-removable wait): `[R1]` P1-3. The decider keys on TOTAL LOOSE/BUFFERS wait,
  which a creator-held convoy dominates, and green-lights 2b for a ~0.1 ms prize => reject; attribute
  to HOLDER CLASS and key 2b on `readonly`-holder wait + FOUND-invalidation count, entry_burst on
  `creator`-holder wait (section 5.4/6.7). **I_Lim**.
- K10 (count measures a non-shipping config): `[R1]` P1-4. A diagnostics-ON count exe runs the 5
  diagnostics-only read-only sites the judged exe does not, over-stating 2b's shipping prize =>
  reject; build the count in the SHIPPING feature set (diagnostics OFF), where the ungated
  GUARDS/MAPPING/PHYSICAL frame lines still give the cross-check (section 5.3/5.4/6.7). **I_Lim**.

What would REFUTE the port overall (not just kill one fix): a shop count showing all four target
locks (GUARDS, MAPPING, PHYSICAL, LOOSE/BUFFERS) below the noise floor while the frame is CPU-bound
elsewhere. That is K1+K2 together. It would mean THEIRS' convoy premise does not hold on our
backend/spot, and the honest outcome is "nothing above the noise floor", not a forced port.

H_Lim note: THEIRS' Bug B produced a Linux GPUVM fault (RADV per-page GPU VM mapping). Our D3D12 path
has no per-page GPUVM map call (CODE: GPU VA is per-resource/per-heap), so that specific fault MODE
is not present here. This is a CODE fact about our implementation, NOT an H_Lim claim that the
underlying race is impossible: the publish-before-visible discipline still applies to our view
records, ticketed windows and any future fast path (section 6.4). Do not mislabel it.

---

## 9. What remains UNKNOWN (U_Lim unless noted)

1. Steady-state LOOSE/BUFFERS ms WAITED/frame at the shop spot. No counters today (CODE). The count
   stage (5.4) settles it. Until then the fix 2 prize is UNKNOWN, not zero.
2. `[R1]` P1-4 RESOLVED IN PART (CODE): the shipping feature set IS diagnostics OFF
   (`RELEASE-0.4.5-exp4.md:103`, `victory-gpu/Cargo.toml:23-25`), so the 5 diagnostics-only sites
   (windows `:5880`, window_use `:5904`, memory `:6117`, extent `:10375`, window_cover `:10837`) do
   NOT run in the judged exe; 2b's shipping surface is the 3 always-on sites `stale_pages` `:2363`
   (upcheck-gated), `spans` `:10443` (inplace-census-level-gated), `near` `:12048` (device-removed-
   gated, rare). Still UNKNOWN: whether those 3 are hit per frame at the shop and their wait share.
   The count (shipping exe, site-tagged) settles it. If quiet, 2b closes for shipping (K1, I_Lim).
3. BUFFERS_CHANGED bump frequency from read-only callers vs real mutations, and the FOUND-cache
   invalidation cost on the 8 thin workers. UNKNOWN; the count sizes it.
4. JOURNAL leaf status (never held across GUARDS, GUARDS never held across JOURNAL). Not re-verified
   here (section 3.4). U_Lim. Does not block 2b/2c/4; blocks a future "changes split".
5. stripes>1 behaviour under the shipped relay arm (THIN=1, memory: relay-on-by-default) at the shop.
   remap_tests pass (CODE) but no game run judged stripes>1 at the shop. The freeze runs used =16 and
   showed the stripe lock quiet (MEASURED, MAX-HOLDER), which is evidence it is safe but not a shop
   prize measurement. UNKNOWN prize.
6. entry_burst=2 prize at the shop (built, default 0). UNKNOWN.
7. D2 (batched notices, stripes-first, PHYSICAL short) prize: unbuilt, unmeasured. The GUARDS wait
   chain it targets is measured at freeze spots (44-53 ms/frame waits, run 082858) but not at the
   shop steady state. UNKNOWN whether it clears the shop noise floor.
8. Whether vice-tay's ~0.3 ms exclusive HOLD figure transfers to our shop (different scene, different
   CPU, hold not wait). THEIRS, unverified here. The count must not key on hold time.
9. The actual ms prize of any fix here. THEIRS' deltas are THEIRS. Our noise floor is ~0.8-1.2 ms
   (MEASURED, PROJECT.md A/B harness). Nothing below it is a prize.
10. `[R1]` The pre-existing `place_for`-publication-vs-remap race (refute ruling 7 context, U_Lim):
    `in_place_let_go` runs from `title_memory_changed` (`watch.rs:7413`) under PHYSICAL+stripes, but
    `loose()`'s `place_for` publication (`shadow.rs:11093`, `inplace.rs:150`
    `OpenExistingHeapFromAddress`) runs under LOOSE.write only, NOT under PHYSICAL/stripes. So an
    in-place window can be published over an address while its remap is in flight, TODAY, regardless
    of 2c. **2c's re-scan does NOT close this and must not be claimed to.** Out of this port's scope;
    flagged for the mapping-path owner. I_Lim/U_Lim, not H_Lim. Not measured here.
11. `[R1]` P2-5: the count's ON-arm waits are the TRY-FIRST path's waits, an estimate of the plain
    path's, not exact (section 5.4). The decider treats them as such; the synthetic control
    calibrates. UNKNOWN how far the try-first convoy differs from the plain take at the shop.

---

## 10. Contract map (rule id -> what the design does -> kept / SILENT / unproven + its test)

| Rule | What this design does | Status | Test |
|---|---|---|---|
| MEM-A14 (replacement atomic from the title's view; a CPU reader never sees a hole) | Fix 3 keeps the per-group outer guard over parallel ops; rejects a per-run split inside a group | KEPT | a_read_in_place_never_meets_the_gap_of_a_remapping (xmem.rs:3175); injected per-run split MUST FAIL (6.5) |
| MEM-A16/A19 (aliases show one page's bytes; run coalescing per-entry semantics) | Fix 1 Bug A control: batched per-block counts fold (block,count), never merge a boundary count once | KEPT (control written, not live today) | runs_group_consecutive_pages_of_one_allocation (:3712), map_aliases_coalesces (:3531); batched_notice_counts_boundary_block_twice (6.3) |
| MEM-A22/A23 (page-mapping copy on the GPU timeline; pool stays mapped) | Fix 1 D2 / MAP_DECOUPLE D3 per-range PHYSICAL; host-side, kit SILENT on host watch | SILENT (host), counted | every_decouple_level_maps_the_same (:3395); copy_page_mappings_lets_a_title_map_run_between_ranges (:3338) |
| WT-A14 (SILENT: what a thread sees during a mapping change; wait bound 2 ms / 1 s, came_back) | Fix 3 stripes reduce reader wait, keep the bound; a default change altering title-visible wait needs sign-off | SILENT, counted first | mapping_no_pages_changes_nothing (:3594); came_back bound unchanged |
| WT-A19/A20 (journal duty: every pre-submit write in the journal; kernel write window) | Fix 2 touches LOOSE/BUFFERS host tables, NOT the journal; no note delayed | KEPT | journal counters WAITS[1]/[2] unchanged by 2b/2c |
| PB-9 (mapping changes serialized; lock order acyclic) | No new order edge in 2b/2c/4; stripes ascending acquisition preserved; `[R1]` per-address driver ordering = PHYSICAL across each range's metadata+host+notices (D3 per range); a future D2 calls=stripes ONLY with stripes across metadata+host + stripe-set-growth retry; free path GUARDS-only (not PHYSICAL-outer); VP_STRIPE->GUARDS and mapping-path LOOSE/BUFFERS before GUARDS added to the order list | KEPT | opposite_order_deadlock_control (6.5); stripes_first_retries_when_a_view_grows_meanwhile (future D2, MAX-FREEZE-LOCK-1:108); sections 3.1/3.2/3.3 [R1] |
| PB-7 (home alive until last referencing resource/fence/landing retires) | Fix 2c re-verify strong_count==1 + references==1 under write before removal | KEPT | let_go_idle_reverifies_after_handout (6.2, Bug B analog) |
| PB-13 (H_Lim: GPU DMA bypasses the CPU dirty bit; landings declared) | Untouched by this port (no landing change) | KEPT (the only H_Lim) | existing declared-landing canary |
| PB-18 (source epoch; flight snapshot) | Untouched (no source-epoch change); fix 2 let_go must not free a shadow a flight still reads (PB-7 covers) | KEPT | existing epoch ladder; 6.2 handout race |
| PB-1..4 (backing identity, generation, stale lookup invalidation) | Fix 2b keeps BUFFERS_CHANGED bumping ONLY on real mutation; read-only callers must not invalidate | KEPT | extent_does_not_invalidate_found (6.1) |
| GX-A10 (free order: fence then wait) | Untouched | KEPT | existing |
| Host table lock modes (LOOSE/BUFFERS RwLock mode), stripes default, entry_burst default, crash probe | Host choices, no console guarantee; count first; byte-identical when off | SILENT (host), sign-off only if title-visible timing changes | off-arm byte-identity (5.4 positive control b); VICTORY_TABLE_WAIT_COUNT / VICTORY_CRASH_BREAKPOINT_ARGS default 0 |

---

## 11. Summary for the refuter

- Fix 1: NOT APPLICABLE as a module port (no um/CARD_USERS here). Transferable lock-split = our
  unbuilt MAP_DECOUPLE D2, count-first. `[R1]` Their invariant 2 conflicts with our measured freeze
  chain if calls=PHYSICAL is held ACROSS the GUARDS notices (K4). Per-address DRIVER ordering today
  rests on PHYSICAL held across each range's metadata+host+notices (`change()`), which D3 keeps PER
  RANGE (releasing PHYSICAL AND stripes together per range, `xmem.rs:1917-1942`); stripes alone do
  NOT serialize driver calls. A future D2 may map calls=stripes ONLY with stripes across
  metadata+host AND the stripe-set-growth retry (sections 2.4/3.2/3.3, K4).
- Fix 2: 2a NOT APPLICABLE (our note is atomics-only; the writer-side lever is entry_burst=2, already
  built). 2b PORTABLE (6 LOOSE + 2 BUFFERS read-only .write sites; the BUFFERS_CHANGED invalidation
  storm is the real lever). 2c PORTABLE with the mandatory write-side re-verify (their Bug B analog,
  K3).
- Fix 3: ALREADY DONE HERE stronger (per-group remapping_in + stripes + range readers); naive per-run
  port NOT APPLICABLE under the PARALLEL default (MAP_THREADS=8); with MAP_THREADS=1 ops are
  sequential and a per-run split is per-address applicable, but stripes>1 already gives reader
  concurrency without breaking group atomicity, so the practical ruling stands (`[R1]` P2-2, K5);
  residual decision is the stripes DEFAULT, count-first; complementary to MAP_DECOUPLE=3, not
  redundant.
- Fix 4: PORTABLE, independent, low risk; our crash.rs has the VirtualQuery pattern but not the
  breakpoint arg-string probe. `[R1]` Add it behind a default-off switch with a FAULT-PROOF kernel
  read (`ReadProcessMemory` on self, the in-tree safecopy/host pattern), NEVER a raw dereference
  (TOCTOU free-between-query-and-read faults inside the handler, P1-1); NO `module_of`/loader lock
  (P1-2); explicit read-capable protection set; user-path redaction (P2-3). Must-fails section 6.6.
- COUNT ONLY FIRST. Their deltas are THEIRS. The ~0.3 ms figure is another Windows line's exclusive
  HOLD time, not wait time; our own measured GUARDS waits (44-53 ms/frame at a heavy spot) are a
  different quantity. Measure WAITS at the shop, separate hold from wait, positive controls. `[R1]`
  The build decider keys only on REMOVABLE, HOLDER-CLASS-ATTRIBUTED wait above the noise floor (2b on
  `readonly`-holder wait + FOUND-invalidation count, entry_burst on `creator`-holder wait), NEVER on
  total wait (P1-3); and it measures the SHIPPING configuration (diagnostics OFF), where the ungated
  GUARDS/MAPPING/PHYSICAL frame lines still give the cross-check (P1-4, section 5.3). If quiet, close
  the area (I_Lim), do not force a port.
- No H_Lim claimed. PB-13 the only H_Lim, untouched. Every kill is I_Lim or U_Lim.
- UNKNOWN: section 9 (eleven items after `[R1]`), chiefly the shop wait counts that do not exist yet
  for LOOSE/BUFFERS, the shipping frequency of the 3 always-on read-only sites, and the pre-existing
  place_for-vs-remap race (out of scope, not fixed by 2c).

---

## 12. Answers to the refute (`[R1]`, LOCK-FREE-PORT-REFUTE-1, BUILD WITH CHANGES, no P0)

Every P1 and P2 is answered in the text above and mapped here to its fix and a NAMED failing test.
Baseline `8c2ad1e` (clean); every site below re-read in `build-l5-pb14`.

### 12.1 Closure table

| Finding | Answered in | The fix | Named test (must-fail unless noted) |
|---|---|---|---|
| **P1-5(a)** stripes do NOT guarantee per-address driver ordering; PHYSICAL across each range's metadata+host does; D3 releases BOTH per range; future D2 needs stripes across metadata+host AND growth retry | 3.2 calls row, 3.3 item 1, 2.4 D2 bullet, 8 K4, 10 PB-9, 11 | Corrected the mechanism: driver ordering = PHYSICAL held across `change()` (`xmem.rs:2196-2268`) per range; D3 (`:1917-1942`) releases PHYSICAL+stripes together per range; stripes = READER gate only. Future D2 discipline = stripes across metadata+host + stripe-set-growth retry (MAX-FREEZE-LOCK-1:83) | `stripes_first_retries_when_a_view_grows_meanwhile` (MAX-FREEZE-LOCK-1:108, future D2); `opposite_order_deadlock_control` (6.5, PB-9) |
| **P1-5(b)** free path is GUARDS-only NOT PHYSICAL-outer; order list omits VP_STRIPE and the LOOSE/BUFFERS takes in title_memory_changed | 3.1 (completed order), 3.3 item 5, 10 PB-9 | Free path (`title_virtual_free:2722/2737`, `XMemFreeDefault:654/655`) holds no PHYSICAL/stripes; `title_memory_freed` GUARDS-only (`watch.rs:7204` under `lock_vp_all:7203`). Added VP_STRIPE (`:3334`, default 0, VP_STRIPE->GUARDS) and mapping-path LOOSE/BUFFERS (`title_memory_changed:7413` before `guards():7424`) to the order list | `a_read_in_place_never_meets_the_gap_of_a_remapping` (`xmem.rs:3175`, existing, must still pass); `opposite_order_deadlock_control` (6.5) |
| **P1-1** Fix 4 VirtualQuery-then-read TOCTOU faults inside the handler | 7 (helper step 2), 6.6, 8 K8 | Fault-proof kernel read `ReadProcessMemory(GetCurrentProcess(),...)` (in-tree: `safecopy.rs:1-12/665`, `host.rs:16190-16200`, `teleport/gameplay.rs:78-84`); NEVER dereference the raw pointer; VirtualQuery for clamp/check only | `breakpoint_probe_survives_free_between_query_and_read` (6.6, INJECTED TOCTOU; raw-deref variant MUST FAIL) |
| **P1-2** Fix 4 must skip module_of (loader lock) and enumerate the read-capable set | 7 (helper step 1 + Safety), 6.6, 8 K8 | No `module_of`/`GetModuleHandleExW`/`GetModuleFileNameW` (`crash.rs:699-718`); reuse only memory_at's query logic `:725-755`; explicit readable set {READONLY, READWRITE, WRITECOPY, EXECUTE_READ, EXECUTE_READWRITE, EXECUTE_WRITECOPY}, exclude NOACCESS/GUARD/pure-EXECUTE/non-canonical | `breakpoint_probe_never_takes_loader_lock`, `breakpoint_probe_enumerates_readable_set` (6.6) |
| **P1-3** decider keys on TOTAL wait, could green-light 2b on creator-held wait | 5.4 (holder-class attribution + decider), 6.7, 8 K9 | Attribute wait to HOLDER CLASS (creator/sweep/in_place/mutate/readonly/read_fast/other) via a leaf register; 2b keys on `readonly`-holder wait + FOUND-invalidation count; entry_burst on `creator`-holder wait; TOTAL never keys | `creator_held_wait_does_not_greenlight_2b` (must-fail), `readonly_held_wait_gates_2b` (positive control), `unknown_holder_class_is_counted` (6.7) |
| **P1-4** count exe needs diagnostics for GUARDS cross-check, biasing the read-only share | 5.3 (premise correction), 5.4 (shipping feature set), 6.7, 8 K10, 9.2 | VERIFIED the `:5949` GUARDS wait line (`guard_lock_line`/`SPLIT_STATS`/`split_note`, `host.rs:16673`) is NOT diagnostics-gated (only `WAITS[3]`/`lock_waits` is). So build the count in the SHIPPING set (diagnostics OFF, `RELEASE-0.4.5-exp4.md:103`): cross-check intact, the 5 diagnostics-only sites absent, no bias. Tag sites diagnostics-only vs always-on; shipping decider keys on always-on only | `shipping_count_excludes_diagnostics_only_sites`, `guards_cross_check_present_in_shipping` (6.7) |
| **P2-1** 2c must re-verify let_go_idle's over-budget second scan | 2.2, 6.2 | Re-verify BOTH scans under the re-acquired write; recompute the idle/shed budget AND over-budget excess (`total-most`) from re-verified state (`shadow.rs:5994-6013`, `over_budget:6045-6058`) | `let_go_idle_over_budget_reverifies_after_handout` (6.2, INJECTED) |
| **P2-2** scope Fix 3 "not applicable on Windows" to the PARALLEL default | 1 table row 3, 4.1, 11 | Scoped to MAP_THREADS=8; with =1 sequential a per-run split is per-address applicable, but stripes>1 already suffices, so the practical ruling stands | `a_read_in_place_never_meets_the_gap_of_a_remapping` (`xmem.rs:3175`); injected per-run split inside a parallel group MUST FAIL (6.5) |
| **P2-3** Fix 4 probe output redaction + first-chance noise | 7 (step 3), 6.6 | Redact user-profile path patterns before printing; default-off switch mitigates per-int3 first-chance printing; no new leak class vs existing report | `breakpoint_probe_redacts_user_paths` (6.6) |
| **P2-4** "copied is a leaf" wording | 3.4 | Corrected: LOOSE/BUFFERS are NOT global leaves (taken under PHYSICAL+stripes in the mapping path); `copied` is held across `watch::asked` in refresh (`shadow.rs:7348-7352`), so not a global leaf; but `window_use`'s copied scope (`:5909-5920`) IS leaf-only, so 2b adds no edge | `window_use_readers_share` (6.1, existing must-fail: copied taking LOOSE back MUST FAIL) |
| **P2-5** try-first waited() perturbs what it measures | 5.4 (perturbation), 9.11 | Stated: ON-arm waits are the try-first path's, an estimate of plain-path wait, not exact; OFF byte-identical; hold-time printing off the hot read path / behind the switch; synthetic control calibrates | `creator_held_wait_does_not_greenlight_2b` / synthetic contention arm (a) (6.7/5.4) pins the counter sees the convoy |

### 12.2 What is BUILDABLE now

- **COUNT STAGE (`VICTORY_TABLE_WAIT_COUNT`)**: BUILDABLE. One commit, launch switch default 0 =
  byte-identical, NOT a cargo feature (works in shipping diagnostics-OFF). Holder-class-attributed
  wait + BUFFERS_CHANGED read-only-vs-mutating bump count + one frame line; built in the SHIPPING
  feature set so it measures the judged configuration with the ungated GUARDS/MAPPING/PHYSICAL
  cross-check intact. Positive controls (a) synthetic contention, (b) off-arm byte-identity, (c)
  shipping cross-check; must-fails 6.7. Decider keys only on removable holder-class-attributed wait
  above the noise floor.
- **FIX 4 (breakpoint arg-string probe, `VICTORY_CRASH_BREAKPOINT_ARGS` default 0)**: BUILDABLE,
  independent of the count. Fault-proof kernel read (no raw dereference), no loader lock, explicit
  readable set, region clamp + cap 256 + fixed buffer, ASCII/UTF-16LE >=4-char/NUL rule, user-path
  redaction. Must-fails 6.6.

### 12.3 What stays GATED (no behaviour arm approved)

- **2b / 2c**: count-gated. Build only if the shipping holder-class-attributed removable wait clears
  the noise floor (2b: `readonly`-holder wait + FOUND-invalidation count; 2c: `sweep`-holder wait).
  Otherwise close (K1, I_Lim). 2c carries the mandatory write-side re-verify of BOTH let_go_idle
  scans (Bug B analog, K3) and does NOT fix the pre-existing place_for-vs-remap race (9.10).
- **Fix 1 D2 / Fix 3 stripes default / entry_burst default**: NOT built from this document. Separate
  decisions on the existing GUARDS/MAPPING/PHYSICAL counters, separate refute. A future D2 must carry
  the corrected driver-ordering discipline (stripes across metadata+host + growth retry, P1-5a).

### 12.4 Corrected lock-order statement and what it means for a future D2

Per-address DRIVER ordering ("two calls on one address reach the driver in metadata order") is
guaranteed by **PHYSICAL held across each range's metadata update AND its host calls AND its
notices** (`change()` `xmem.rs:2196-2268`), NOT by the stripe set. Stripes are the per-address
READER-exclusion gate; every stripes take is under PHYSICAL (`watch.rs:6977-6978`). MAP_DECOUPLE D3
(`xmem.rs:1917-1942`) releases PHYSICAL AND stripes together PER RANGE, preserving the guarantee
because each range's PHYSICAL hold still covers its own metadata+host+notices. The free path is
GUARDS-only (NOT PHYSICAL-outer). Completed order: mapping path PHYSICAL -> stripes(W) -> {TICKETS,
lazy, RANGES, VIEWS} -> LOOSE/BUFFERS (`title_memory_changed:7413`) -> VP_STRIPE (default off) ->
GUARDS; free path GUARDS-only.

**For a future D2** (drop PHYSICAL before host calls, batch notices): THEIRS' invariant 2 survives
ONLY if (1) stripes are held across the range's metadata+host (so they, not PHYSICAL, now serialize
same-address callers), AND (2) the stripe-set-growth retry recomputes the union when a view grows
into a new chunk (MAX-FREEZE-LOCK-1:83; test `stripes_first_retries_when_a_view_grows_meanwhile`).
Without (2) a stale stripe set lets a same-address caller enter on a chunk the first caller no
longer covers. `calls=stripes` is therefore a viable ADAPTATION for D2, never a description of
today's guarantee. D2 is count-first and not approved here.

### 12.5 What remains UNKNOWN (U_Lim)

Section 9 (eleven items). Chiefly: shipping steady-state LOOSE/BUFFERS ms WAITED/frame and the
holder-class shares (no counters today; the count settles them); the shipping per-frame frequency of
the 3 always-on read-only sites (stale_pages/spans/near); JOURNAL leaf status (9.4, blocks a future
"changes split", not 2b/2c/4); stripes>1 / entry_burst=2 / D2 prize at the shop (unmeasured, no
behaviour arm); the pre-existing place_for-vs-remap race (9.10, out of scope, not fixed by 2c); the
try-first-vs-plain convoy difference (9.11). THEIRS' deltas stay THEIRS. No H_Lim claimed; PB-13 the
only H_Lim, untouched. Every kill is I_Lim or U_Lim.
