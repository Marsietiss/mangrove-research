# LOCK-FREE-PORT-REFUTE-1: independent refute of LOCK-FREE-PORT-DESIGN-1

Independent refuter (not the author). Documents only: no code, no cargo, no game, no network
write, no worktree edit, no subagent, no background loop.

## VERDICT: BUILD WITH CHANGES

Build the COUNT stage (VICTORY_TABLE_WAIT_COUNT) and Fix 4 (breakpoint args probe) with the
named P1 fixes below. Fixes 2b/2c stay gated behind the count, as the design proposes. No
behaviour arm (D2, stripes default, entry_burst default) builds from this document. Correct the
two ruling-4 mechanism claims in the design text before any future D2. No P0 blocks the count
stage; the P1s are implementation requirements and design-text corrections, each with a smallest
fix. Every limit below is I_Lim or U_Lim. PB-13 stays the only H_Lim and is untouched.

Baseline verified: `build-l5-pb14` HEAD = `8c2ad1e1de86b36af82b5caf7e20c96de27917a7`,
`git status` clean. Every decisive `crates/...` line below was re-read in that worktree (paths
relative to `crates/victory-gpu/src/` unless prefixed `victory-hle` or `victory-loader`).

Sources used (holy-grail rule, per source):
- graphify-code: the kept snapshot (`src-current`) is a DIFFERENT commit, so per the design's own
  discipline every decisive line was re-read in `8c2ad1e` directly; the graph was not trusted for
  line numbers. Absence claims (ruling 1) were checked by grep over the baseline `crates/`.
- graphify-notes / prior notes: topic context read here via MAX-FREEZE-LOCK-1.md, the contracts
  (`docs/contracts/` MEM, WT, zero-copy PB-1..18), `docs/anchors/LOCK_ORDER.md`, and the design.
- graphify-kit: kit facts used are already paraphrased into `docs/contracts/` (rule ids are our
  own); no kit text reproduced. MEM-A14/A16/A19/A22/A23, WT-A14/A19/A20, PB-5/7/9/13/18 read.
- Exa: NOT used. No web fact decides a host RwLock mode, a lock-order edge, or a refcount race in
  our own tree; THEIRS' two hardware bugs are Linux GPUVM behaviour and our D3D12 path has no
  per-page GPUVM map call (CODE below). Nothing here rests on a web claim.
- THEIRS (untrusted data): `ref/contrib-20261203/lock-free-unified-memory-and-table-contention.md`
  and `vice-tay-research-message.md`. Their deltas are THEIRS, never a prize on our bar.

---

## 1. Per-ruling check

### Ruling 1 (Fix 1 NOT APPLICABLE: no um / CARD_USERS / per-page GPU VA refcount): SUSTAINED

- No `um` module path (`(^|[^a-zA-Z_])um::` over `crates/`: no match). No `CARD_USERS`,
  `uses_pages`, `show_fresh`, `zero_fresh` anywhere. The only `unplaced` hits are test-message
  strings about buffer placement (`shadow.rs:12961/12965/13001`), not a page refcount.
- Checked for a per-page refcount UNDER ANOTHER NAME (the brief's question). None is a
  driver-mapping refcount:
  - `Section.committed` = `Box<[AtomicU64]>`, "a bit per page: committed" (`victory-hle
    modules/xmem.rs:687`): per-page BITS, not a count of mappings.
  - `Shown.pages` = `HashMap<(section,index), Vec<usize>>` (`xmem.rs:892`); `note`/`forget`
    (`xmem.rs:908-934`) push/retain the ADDRESS per page: a per-address-per-page list, not a
    merged integer refcount.
  - Guards `protected`/`clean`/`aliased` = `Blocks` = `BTreeMap<usize, Box<[u64; WORDS]>>`
    (`watch.rs:3043`, fields `:3202/3204/3223`): per-block BITSET (`aliased.insert(block)`
    `:5179`), idempotent.
  - `MappingRanges(u64)` bit OR (`watch/mapping.rs:37-49`).
- GPU VA is per-resource (`buffer.GetGPUVirtualAddress()` `shadow.rs:11124`) or per-opened-heap
  (`OpenExistingHeapFromAddress`/`...1` `inplace.rs:235-236`), not per-64KiB-page refcounted
  driver mappings. The title's map calls hit PHYSICAL (host views per page, `MapViewOfFile3` /
  `UnmapViewOfFile2`), not a per-page GPUVM map mutex.
- Conclusion: the large lever THEIRS' Fix 1 targets (a lock-free per-page GPU VA refcount) has no
  analog here. The ruling is right; nothing was dismissed. The transferable lock-split is our
  unbuilt MAP_DECOUPLE D2 (no `_many` notice functions exist: grep for
  `fn (title_memory_splitting_many|unmapping_many|remapped_many|...)` = no match). SUSTAINED.

### Ruling 2 (Fix 2a NOT APPLICABLE: note() is atomics-only): SUSTAINED

- `note` closure `shadow.rs:11050-11065`: `host::moment()`, `used.load/store`,
  `asked[0].fetch_min`, `asked[1].fetch_max`, `unsized_asks.fetch_add`. Transitive reach checked:
  - `host::moment()` (`host.rs:140-142`) = `frame::current() << 32 | coarse_ms()/100`.
    `frame::current()` (`frame.rs:197-199`) = `FRAME.load(Relaxed)`. `coarse_ms()`
    (`host.rs:127-134`) = `GetTickCount64()` minus a `OnceLock` BEGAN (one-time init; steady state
    a tick read). No lock of ours, no driver call, no allocation on the hot path.
  - The rest are relaxed atomics on the Shadow.
- So `note()` cannot reach a driver call or a lock transitively. THEIRS' convoy
  (note -> asks -> um::uses_pages -> Vulkan call under LOOSE.read) does not exist here. The read
  fast path `shadow.rs:11068-11072` calls note under LOOSE.read and returns a clone; the comment
  invariant `:11049` ("Under the lock, with the handing out: see let_go_idle") keeps the
  strong_count observation atomic with the handout. Dropping the guard before note would break
  that for zero benefit. The writer-side cost is window creation under LOOSE.write
  (`:11074-11158`: place_for/placeonion/placegarlic/window_mapped_for/new_window, card buffer),
  already addressed by `loose_ticketed` (`:11175-11232`, re-check before publish `:11215`,
  entry_burst 2 `perf.rs:1463-1478` default 0). SUSTAINED.
- Note (immaterial): `coarse_ms`'s BEGAN `get_or_init` runs `now_ms()` once on the first call; the
  steady-state note path is lock-free. Does not change the ruling.

### Ruling 3 (Fix 3 ALREADY DONE HERE STRONGER; parallel ops under one group guard): SUSTAINED, with a P2 scoping note

- Already-done mechanism verified: `MAPPING` RwLock `watch.rs:6720`; `title_memory_remapping`
  `:6956`; `title_memory_remapping_in(needed)` `:6980` (range-scoped; stripes==1 falls back to the
  global lock `:6981-6982`); `reading_range` `:7048`; `read_mapping` `:7063`; striped ticket lock
  `watch/mapping.rs:23` (`VICTORY_MAPPING_STRIPES` launch default "1"), fair `Stripe` `:80-134`
  (next/serving ticket), `take` `:136-145` ascending (`trailing_zeros`). `MappingRanges::add`
  `:39-49` bit OR.
- Per-64-page GROUP scoping verified: `scatter` `xmem.rs:1997`, `remapping_in` per group `:1989`
  (map_aliases) and `:2049` (scatter), `GROUP=64` `:2056`, `map_aliases` per group `:1971-1991`.
- Parallelism verified: `change()` `xmem.rs:2196` -> `pool::all` `:2250`; pool mod `:2277-2394`;
  `Batch.work` `:2294-2306` claims ops via `next.fetch_add`; `pool()` `:2314-2325` spawns
  `(1..asked_threads().unwrap_or(WIDE).max(side_by_side()))` threads named "mapping {i}"
  (`:2319-2322`); `VICTORY_MAP_THREADS` default "8" `:2058`; `pool::all` `:2353-2393` runs inline
  if <3 (`:2355`), else distributes and the caller works too (`:2378`), waiting on `over`. The
  per-group `remapping_in` guard is taken by the CALLER before `change()` and held across
  `pool::all`; the per-view notices (forget `:2217`, unmapping `:2219`, note `:2256`, remapped
  `:2257`, view `:2258`, views.insert `:2259`) are made by the caller before/after the pool batch,
  under PHYSICAL + stripes. So a group of up to 64 pages is mapped by up to 8 threads under ONE
  group guard. A per-run split INSIDE a parallel group would let a reader enter while another
  run's ops are in flight (MEM-A14 replacement atomicity / WT-A14 SILENT wait bound; test
  `a_read_in_place_never_meets_the_gap_of_a_remapping` `xmem.rs:3175`). THEIRS' own note says keep
  the outer guard on Windows. SUSTAINED.
- P2 scoping (see P2-2): "NOT APPLICABLE on Windows" holds for the PARALLEL default
  (MAP_THREADS=8). With `VICTORY_MAP_THREADS=1` (the freeze runs' config, MAX-FREEZE-LOCK-1 env)
  ops run sequentially and THEIRS' per-run split IS per-address applicable. The practical ruling
  (use stripes, do not port the per-run split) is still sound because stripes>1 already gives
  reader concurrency without breaking group atomicity. Scope the blanket claim.

### Ruling 4 (THE LOCK-ORDER MAPPING, calls=stripes not PHYSICAL): CONCLUSION SUSTAINED, TWO MECHANISM CLAIMS OVERTURNED (P1-5)

The design's practical conclusion is right: do NOT adopt THEIRS' invariant 2 with calls=PHYSICAL
held across the per-view GUARDS notices (that is the measured B/C freeze chain, MAX-FREEZE-LOCK-1:
PHYSICAL held across 2-4 GUARDS takes per view; a slow GUARDS holder stalls every title map call
through PHYSICAL). The decouple direction (D3 per-range PHYSICAL, D2 batched notices unbuilt) is
the fix. But two claims the mapping rests on are WRONG in `8c2ad1e` and must be corrected:

(a) OVERTURNED: "stripes guarantee per-address driver ordering (two calls on one address reach the
driver in metadata order)". In our tree stripes do NOT serialize driver calls between two
concurrent callers; PHYSICAL does.
- Every stripes take is under PHYSICAL: `title_memory_remapping_in`'s own comment
  (`watch.rs:6977-6978`) "The caller holds the view table, so the ranges cannot change while the
  stripes are taken"; `scatter` takes `physical()` `xmem.rs:2006` THEN `remapping_in` `:2049`;
  `map_alias` `:1867` then `:1873`; `map_aliases` coalesced `:1935` then `:1940`.
- Under MAP_DECOUPLE D3 (`map_aliases`, `xmem.rs:1917-1942`) PHYSICAL AND stripes are BOTH taken
  and released PER RANGE (`physical()` `:1935`, `remapping_in` `:1940`, both drop at the end of
  each range iteration; `let_the_waiters_in()` `:1931` yields between ranges). The comment
  `:1924-1926` says "each range holds its stripes from before its unmap to after its map" — per
  range, NOT across the whole batch. The design's section 3.3 phrasing "stripes held across the
  whole change while PHYSICAL is released per range" does not describe D3.
- Driver ordering on one address is guaranteed because `change()` holds PHYSICAL across the
  range's metadata update AND its host calls (`pool::all` `:2250`) AND its notices
  (`xmem.rs:2196-2267`). Two concurrent calls on one address serialize on PHYSICAL; metadata order
  = driver order. THEIRS' invariant 2 is preserved today by PHYSICAL-per-range, with stripes for
  READER exclusion. A future D2 that drops PHYSICAL before host calls keeps invariant 2 ONLY if
  stripes are held across metadata+host AND the stripe set is recomputed/retried when a view grows
  into a new chunk (MAX-FREEZE-LOCK-1 D2 "stripes first ... if the stripe set grew, let everything
  go and retry with the union"). The design's section 3.3 omits that retry; without it a stale
  stripe set lets a same-address caller enter on a chunk the first caller no longer covers.

(b) OVERTURNED: "The free path is xmem title_virtual_free -> PHYSICAL -> watch::title_memory_freed
-> GUARDS (PHYSICAL outer)" (design section 3.3 item 5).
- `title_virtual_free` (`xmem.rs:2698-2742`) calls `title_memory_freed` (`:2722`) and `VirtualFree`
  (`:2737`) WITHOUT holding PHYSICAL. The only `physical()` (`:2702`) is a temporary inside the
  `lowprivate::any() && refuses_free(&physical(), ...)` condition, dropped at the end of that
  expression. No stripes either.
- `XMemFreeDefault` (`xmem.rs:634-663`) likewise calls `title_memory_freed` (`:654`) then
  `VirtualFree` (`:655`) with no PHYSICAL/stripes.
- `title_memory_freed` (`watch.rs:7176-7255`) takes GUARDS (`guards()` `:7204`, under
  `lock_vp_all()` `:7203`) but NO remapping guard. `remap_invalidate` (`:7100-7106`) only bumps
  REMAP_EPOCH and invalidates a cache.
- So the free path is GUARDS-only (plus the default-off VP_STRIPE layer), NOT PHYSICAL-outer. This
  is pre-existing and NOT a hazard for 2b/2c/4 (they do not touch the free path), but the design's
  "verified direction" enumeration is wrong, and its proven-order list is incomplete: it omits
  VP_STRIPE (`watch.rs:3334`, `VICTORY_GUARD_SHARDED` default 0, order VP_STRIPE -> GUARDS,
  `lock_vp_all` taken before GUARDS by mapping/free `:7423/7203`) and the LOOSE/BUFFERS takes in
  the mapping path (`title_memory_changed` `watch.rs:7403` calls `inplace::title_memory_freeing`
  `:7413` -> `in_place_let_go` LOOSE.write+BUFFERS.write, BEFORE `guards()` `:7424`).

Net: the calls=stripes mapping is a viable ADAPTATION for a future D2 (stripes as the reader gate,
PHYSICAL releasable per range), but the design must state that per-address DRIVER ordering rests
on PHYSICAL held across each range's metadata+host calls (D3 keeps this), that stripes alone do
not provide it, and that the free path is not PHYSICAL-outer. Correct the text before any D2.
PB-9 acyclicity is preserved by 2b/2c/4 (no new edge, see ruling 6); the ascending stripe
acquisition (`mapping.rs:136-145`) and the `remapping_in` union-per-group (`watch.rs:6987-6990`)
are unchanged. Class I_Lim (descriptive errors + a future-D2 discipline), not H_Lim.

### Ruling 5 (THE COUNT PREMISE: hold != wait; LOOSE/BUFFERS have no wait counters): SUSTAINED

- vice-tay figure verified: `vice-tay-research-message.md:120` "Exclusive guard-lock time: only
  ~0.3 ms per frame, so fault waits come from CPU saturation, not lock holding." That is exclusive
  HOLD time, THEIRS, a different Windows line, walking scene. The design correctly labels it
  THEIRS and does not treat it as refuting our contention premise.
- Our own figures verified verbatim: `take_spinning` doc `watch.rs:3451-3457` (run 082858,
  VICTORY_GUARD_LOCK_PROFILE): "held the guards' lock 6 ms a frame in all, some 1,100 takes of
  5-20 us each, and its takers waited 44-53 ms a frame for it" — the wait is sleep/wake latency,
  not the hold. The existing profile line prints BOTH: `watch.rs:4070` "held {:.2} ms, waited for
  {:.2} ms"; frame line `:5949` "guards' lock per frame, all threads: {waits:.0} takes waited
  {:.2} ms". So hold and wait are already separated by an existing counter.
- Counter absence verified: LOOSE/BUFFERS acquisition sites are plain locks, no `waited()` hook:
  `shadow.rs:11068` `LOOSE.read()`, `:11074` `LOOSE.write()`, `:10291` `BUFFERS.write()`,
  `:10351` `BUFFERS.read()`. Only entry_burst ticket waits exist (`note_window` `:11194/11204`).
  GUARDS WAITS[3] `watch.rs:570` (diagnostics), JOURNAL WAITS[1]/[2] via `journal()`/`journal_mut()`
  `:552-564`, MAPPING stripes WAITS `mapping.rs:6`/`take_waits:15`, PHYSICAL_WAITERS `xmem.rs:964`,
  holders `holders.rs:149-158` (VICTORY_FREEZE_HOLDER). All as the design cites.
- The try-first `waited()` pattern (`watch.rs:573-580`) counts only when the fast try fails; the
  non-diagnostics build is a pass-through (`:582-585`). Perturbation and decider soundness: see
  P1-3 and P1-4. SUSTAINED on the distinction and the absence.

### Ruling 6 (Fix 2b: six LOOSE + two BUFFERS read-only sites; BUFFERS_CHANGED bump): SUSTAINED

Each site re-read and genuinely read-only:
- `shadow.rs:2363` stale_pages: `LOOSE.write()...values().cloned()` into a Vec; the temporary
  guard drops at the end of the statement; the copied lock (`:2381`) and `watch::writes` (`:2377`)
  are taken AFTER the guard drops. Read-only w.r.t. the map.
- `:5883` windows (diagnostics): sums `asked[0]/[1]` atomics. Read-only.
- `:5907` window_use (diagnostics): under the map guard takes each `s.copied.lock()` (`:5909`),
  reads `copied.pages`, calls `host::references(&s.buffer)` (`:5912`, a COM AddRef/Release pair
  `host.rs:656-667`, atomic refcount, free-threaded), `Arc::strong_count` (`:5916`),
  `unsized_asks` (`:5920`). No map mutation. The copied scope here is leaf-only (does NOT call
  watch::asked or take LOOSE back).
- `:6120` memory (diagnostics): dedup by `Arc::as_ptr`, sum `s.len`. Read-only.
- `:10443` spans: `buffers_read()` first (temporary dropped), then `LOOSE.write()...keys()`.
  Read-only; sequential BUFFERS-then-LOOSE, not nested.
- `:10839` window_cover (diagnostics): `cover(loose.keys())`. Read-only.
- `:10377` extent (diagnostics): `buffers().range(..).rev().take(64).find(...)`. Read-only.
- `:12048` near (device-removed report, NOT diagnostics-gated): `buffers().values()...collect()`
  then `LOOSE.read()` (`:12053`). Read-only.
- BUFFERS_CHANGED claim verified: `buffers()` (`:10290-10295`) is the ONLY write accessor and bumps
  `BUFFERS_CHANGED` (`:10293`, SeqCst). Every mutation goes through it: register `:10357`,
  unregister `:10370`, in_place_let_go `:10421`, lookup/copy paths `:10535/10623`, tests
  `:13922/13939`. Raw `BUFFERS.write` appears only inside `buffers()`; `BUFFERS.read` only in
  `buffers_read()`; `BUFFERS.try_read` in `others_hold` (`:10391`). FOUND (`:10307-10348`) keys on
  `(address, len, changed)`; `found()` (`:10326-10337`) upgrades the Weak and re-checks the
  generation with a SeqCst fence (`:10335-10336`). Skipping the bump on extent/near keeps the
  generation unchanged, so cached answers survive AND remain correct (no mutation occurred). No
  consumer depends on a read-only caller's bump. The real lever is removing the needless
  invalidation of all thin workers' FOUND caches. SUSTAINED.
- No new lock-order edge from the mode conversion: window_use's LOOSE -> copied is leaf-only;
  spans/stale_pages take BUFFERS then LOOSE sequentially; in_place_let_go takes LOOSE (`:10411`,
  dropped `:10418`) then BUFFERS (`:10421`) sequentially. No copied -> LOOSE edge found (the
  refresh path that holds copied across `watch::asked` is `shadow.rs:7348-7352`, which takes
  watch locks, not LOOSE). Converting .write to .read at these sites cannot introduce a cycle that
  the existing .write does not already have. The must-fail `window_use_readers_share` is the right
  control. SUSTAINED. (P2-4: correct the design's "LOOSE/BUFFERS are leaves" wording; copied is
  not a GLOBAL leaf, but window_use's copied scope is.)

### Ruling 7 (Fix 2c: pre-check under read + mandatory write-side re-verify): SUSTAINED, with P2-1

- `let_go_idle` (`shadow.rs:5943-6037`) holds LOOSE.write from scan to removal (`:5948`), invariant
  comment `:5946-5947`, `strong_count==1 && references==1 && old` (`:5967-5969`), removal `:5981`.
  `loose()` hands out clones under the same lock (read fast path `:11068-11071`), so the handout
  race is real: between a read-precheck drop and the write re-acquire, `loose()` can bump
  strong_count 1->2, or a descriptor slot can bump `references` 1->2, or `used` can refresh. The
  write-side re-verify (strong_count==1 AND references==1 AND still idle AND still present) is
  mandatory and covers the handout. THEIRS' Bug B analog maps correctly. The injected must-fail
  `let_go_idle_reverifies_after_handout` CAN fail: a blind-remove variant removes W while a list
  holds a clone (strong_count 2), and the assert "W still in table, bytes readable" fails.
- `in_place_let_go` (`:10407-10436`): LOOSE.write scan+remove of `place.is_some()` overlaps
  (`:10411-10417`), then BUFFERS via `buffers()` (`:10421-10426`), sequential. The pre-check port
  must re-scan under write (a `place_for` publication between drop and write changes the entry
  set). The must-fail `in_place_let_go_rescans_under_write` CAN fail: blind removal of the
  pre-checked key misses a newly published overlapping window, leaving a stale in-place window
  over a remapped range.
- P2-1: `let_go_idle` has a SECOND removal scan under the same write guard, the over-budget path
  (`:5994-6013`, `over_budget` `:6045-6058`). The design's 2c re-verify text names only the idle
  candidates. Both scans must re-verify under the re-acquired write, and the over-budget math
  (total/over_budget) must be recomputed after re-verify (a handed-out clone changes it).
- Context (U_Lim, pre-existing, NOT introduced by 2c and NOT fixed by it): `in_place_let_go` is
  called from `title_memory_changed` (`watch.rs:7413`) under PHYSICAL+stripes, but `loose()`'s
  `place_for` publication (`shadow.rs:11093`, `inplace.rs:150` OpenExistingHeapFromAddress) runs
  under LOOSE.write only, NOT under PHYSICAL/stripes. So an in-place window can be published over
  an address while its remap is in flight, today, regardless of 2c. The 2c re-scan does not close
  that and must not be claimed to. It is out of this port's scope; flag it for the mapping-path
  owner. Class I_Lim/U_Lim, not H_Lim.

### Ruling 8 (Fix 4: breakpoint assert-text probe safety): PARTLY SUSTAINED, CONDITIONS INSUFFICIENT (P1-1, P1-2)

What is already there (verified): FATAL includes EXCEPTION_BREAKPOINT (`victory-loader
crash.rs:128-135`); first-chance handler `:469-480`; unhandled `:487-490`; `report` `:553-629`
dumps GPRs hex `:588-609` (rcx/rdx `:592-593`, r8/r9 `:600-601`); `memory_at` `:725-760` does
VirtualQuery with MEM_FREE/MEM_RESERVE/PAGE_GUARD/PAGE_NOACCESS checks and module naming, used
ONLY for the ACCESS_VIOLATION fault address (`:565`); `thrown` `:518-549`; `instruction_bytes`
`:499-506` (page clamp); SAID try_lock `:104-108`; title_output `:85-109`; append_to_log `:73-83`.
No breakpoint arg-string probe exists (report's detail has no EXCEPTION_BREAKPOINT branch). The
design's "PORTABLE, not already done" is right.

But the proposed safety conditions are NOT sufficient as written:
- P1-1 (TOCTOU fault inside the handler): `memory_at` only QUERIES; it never dereferences the
  address. The probe must READ the bytes. VirtualQuery-then-read is not atomic: another thread can
  VirtualFree/decommit the region between the query and the read, and the probe then faults INSIDE
  the exception handler. Sequence: title int3 with rcx -> a heap string; handler VirtualQuery says
  MEM_COMMIT+READWRITE; a streaming free VirtualFree's that heap; probe dereferences ->
  ACCESS_VIOLATION inside VEH -> nested exception, handler re-entered (AV is in FATAL) ->
  recursion/abort, turning a recoverable assert into a crash. The must-fail
  `breakpoint_probe_refuses_unreadable` covers the STATIC unreadable case but NOT this race.
  Smallest fix: read through a fault-proof API (`ReadProcessMemory(GetCurrentProcess(), addr, buf,
  n, &got)` or `NtReadVirtualMemory`), which probes in the kernel and returns failure instead of
  raising; keep the VirtualQuery clamp for the length, never dereference the raw pointer. Add a
  must-fail that frees the region between query and read (or pins that the probe uses the
  fault-proof read). Class I_Lim.
- P1-2 (loader lock + readable set): the probe must NOT call `module_of`
  (`GetModuleHandleExW`/`GetModuleFileNameW`, `crash.rs:700-717`), which takes the loader lock; a
  breakpoint inside a loader call would deadlock. "Reusable the memory_at pattern" must mean the
  VirtualQuery state/protect check ONLY, not module_of. And "readable protection" must enumerate
  the read-capable set (READONLY/READWRITE/WRITECOPY/EXECUTE_READ/EXECUTE_READWRITE/
  EXECUTE_WRITECOPY), excluding PAGE_NOACCESS, PAGE_GUARD, and pure execute. Smallest fix: probe =
  VirtualQuery state/protect check + fault-proof read; no module_of; explicit readable set. Class
  I_Lim.
- The clamp (RegionSize - (addr - BaseAddress), cap 256), the >=4-char printable/NUL rule, the
  non-canonical guard (VirtualQuery n==0), and the default-off switch
  (VICTORY_CRASH_BREAKPOINT_ARGS) are correct. P2-3: redact user-path patterns before printing
  (crash logs are sometimes posted); first-chance breakpoints print on every int3 (switch off
  mitigates). With P1-1/P1-2 fixed, Fix 4 is buildable independent of the count.

### Ruling 9 (Bug A alignment must-fail is hypothetical; idempotence): SUSTAINED

- No CARD_USERS / per-page integer refcount today (ruling 1). `MappingRanges::add`
  (`mapping.rs:39-49`) is bit OR (idempotent, no count). Guards `Blocks` is a bitset
  (`watch.rs:3043`, `aliased.insert` `:5179`). `Shown` is per-address-per-page Vec
  (`xmem.rs:892/908-934`), not a merged count. No `_many` notice functions exist. So a batched
  notice cannot double-count a boundary block today: there is no per-block integer count to
  double. The PB-5 fixture (start 128B before boundary, len 3*64KiB+256 -> five pages) is correctly
  written for a FUTURE D2 batched per-block count, and the existing coalescing tests
  (`runs_group_consecutive_pages_of_one_allocation` `xmem.rs:3712`,
  `map_aliases_coalesces_contiguous_runs_and_reuses_exact_views` `:3531`) pin that per-page
  shown/forget records survive host-view coalescing. The control is hypothetical, not live.
  SUSTAINED. (If a future batched notice folds (block,count) pairs, the fixture becomes live; the
  design says so.)

### Ruling 10 (build decider keys only on removable wait above the noise floor): PARTLY SUSTAINED, P1-3

- The decider is right to key on WAIT not HOLD, and on OUR shop counters not THEIRS' deltas, and
  to close the area below the ~0.8-1.2 ms noise floor (PROJECT.md A/B harness). The noise floor is
  a frame-time A/B resolution, so using it as a wait threshold is conservative (a sub-floor wait
  is not worth a build cycle). Sound in direction.
- P1-3 (could green-light a non-removable component): the decider keys on TOTAL LOOSE/BUFFERS ms
  WAITED plus "read-only-write share non-trivial". Total wait can be dominated by the heavy
  creator under LOOSE.write (window creation: place_for/OpenExistingHeapFromAddress,
  new_window/shared_buffer, card buffer), which 2b (converting read-only callers) does NOT remove;
  entry_burst=2 (already built) is the lever for that. The waiter-site tag tells who WAITS, not who
  HOLDS. Sequence: at shop LOOSE.write waits 3 ms/frame, ~90% caused by one creator holding write
  across OpenExistingHeapFromAddress; read-only callers are 30% of write TAKES but contribute
  ~0.1 ms of the wait; decider sees 3 ms > floor + 30% share -> builds 2b -> prize ~0.1 ms, below
  floor. Smallest fix: attribute wait to HOLDER class (reuse the holders.rs holding/waiting tokens,
  or a paired waiter-site x holder-site counter), and decide 2b on the wait caused by read-only
  callers' OWN write takes plus the FOUND-invalidation count, not total wait; decide entry_burst on
  the creator-held wait. The new counter's `BUFFERS_CHANGED bumps read-only vs mutating` count is
  the right size for the invalidation lever; keep it. Class I_Lim.
- P1-4 (count exe feature set / measurement bias): GUARDS WAITS[3] and the frame line `:5949` are
  `#[cfg(feature = "diagnostics")]`; the 5.4c cross-check needs them, so the count exe must enable
  diagnostics. But diagnostics ALSO enables the read-only .write callers 2b targets
  (windows/window_use/memory/window_cover/extent), so the counted read-only-write share and LOOSE
  contention include callers the judged release exe (diagnostics off) may not run. The count then
  over-states 2b's prize for the release config. Smallest fix: state the count exe's feature set;
  split the read-only-write share by diagnostics-only vs always-on sites (spans/stale_pages/near);
  interpret the decider against the release feature set, or add a diagnostics-off count phase for
  the always-on sites. The new VICTORY_TABLE_WAIT_COUNT counter is behind its own launch switch
  (not the feature), which is correct; the bias is in the cross-check and the share. Class
  I_Lim/U_Lim.
- Perturbation of the try-first pattern: the ON arm replaces a plain `.read()` with try-first then
  fallback, which under contention adds a failed try (a syscall) before the blocking take, and can
  change convoy dynamics slightly versus the plain path. The OFF arm is byte-identical (one
  relaxed load), as designed. The measured waits are therefore the try-first path's waits, not
  necessarily the plain path's; acceptable for a count, but note it so the decider does not treat
  the count as the exact plain-path wait. Hold-time printing ("if cheap") adds a timestamp pair per
  critical section; keep it off the hot read path or behind the same switch. P2.

---

## 2. Findings on the portable parts (ranked)

No P0. The count stage and Fix 4 (with fixes) are buildable; 2b/2c stay count-gated.

### P1-1 Fix 4 probe can fault inside the handler (TOCTOU). Class I_Lim.
Sequence and smallest fix in ruling 8. Use a fault-proof read (ReadProcessMemory on self /
NtReadVirtualMemory); never dereference the raw register pointer after VirtualQuery. Add a
must-fail for the free-between-query-and-read race. Blocks Fix 4 as written; does not block the
count.

### P1-2 Fix 4 probe must avoid the loader lock and enumerate the readable set. Class I_Lim.
No module_of in the probe; explicit read-capable protection set; exclude PAGE_GUARD/NOACCESS/
non-canonical. Smallest fix in ruling 8.

### P1-3 Build decider can green-light 2b on non-removable (creator-held) wait. Class I_Lim.
Attribute wait to holder class; decide 2b on read-only callers' own write-take wait + the
FOUND-invalidation count; decide entry_burst on creator-held wait. Smallest fix in ruling 10.

### P1-4 Count exe needs diagnostics for the GUARDS cross-check, which biases the read-only-write
share. Class I_Lim/U_Lim.
State the feature set; split diagnostics-only vs always-on sites; interpret against the release
config or add a diagnostics-off phase. Smallest fix in ruling 10.

### P1-5 Ruling-4 mechanism claims wrong; correct the design text before any D2. Class I_Lim.
(a) stripes do NOT guarantee per-address driver ordering; PHYSICAL held across each range's
metadata+host calls does (D3 releases both per range). A future D2 dropping PHYSICAL before host
calls needs stripes across metadata+host AND the stripe-set-growth retry. (b) The free path
(title_virtual_free / XMemFreeDefault -> title_memory_freed) is GUARDS-only, NOT PHYSICAL-outer;
the proven-order list omits VP_STRIPE (default off) and the LOOSE/BUFFERS takes in
title_memory_changed before GUARDS. Evidence in ruling 4. Does not block 2b/2c/4 (no new edge).

### P2-1 2c re-verify must cover let_go_idle's over-budget removal path too.
`shadow.rs:5994-6013` is a second scan under the same write guard; re-verify both, recompute the
budget math after re-verify. Add a must-fail on the over-budget handout.

### P2-2 Scope Fix 3's "NOT APPLICABLE on Windows" to the parallel default.
With MAP_THREADS=1 the per-run split is per-address applicable; the practical ruling (use stripes)
stands. Note the config dependence.

### P2-3 Fix 4 redaction and noise.
Redact user-path patterns before printing; first-chance breakpoints print on every int3 (default-off
switch mitigates). No new leak class versus the existing report (thrown/title_output already print
game strings).

### P2-4 Correct "LOOSE/BUFFERS are leaves" wording.
copied is held across watch::asked in refresh paths (`shadow.rs:7348-7352`), so it is not a global
leaf; window_use's copied scope is leaf-only, so 2b adds no edge. spans/stale_pages are
BUFFERS-then-LOOSE sequential; in_place_let_go LOOSE-then-BUFFERS sequential.

### P2-5 Try-first count perturbation.
The ON arm's try-first differs from the plain take under contention; note that the count measures
the try-first path. Keep hold-time printing off the hot read path or behind the switch.

---

## 3. What I tried and could NOT break

- Ruling 1 absence: grepped `crates/` for um/CARD_USERS/uses_pages/show_fresh/zero_fresh/unplaced
  and for a per-page refcount under other names (committed bits, Shown Vec, Blocks bitset,
  MappingRanges OR). Found none that is a driver-mapping refcount. Could not find a dismissed
  large lever.
- Ruling 2a note() reach: traced moment -> frame::current (atomic) + coarse_ms (tick/OnceLock);
  used/asked/unsized_asks atomics. Could not reach a driver call or a lock of ours from note().
- Ruling 6 read-only sites: re-read all six LOOSE and two BUFFERS sites; each only clones Arcs,
  sums atomics, reads keys, or (window_use) takes a leaf copied + COM references. Could not find a
  mutating site, nor a consumer that needs the read-only BUFFERS_CHANGED bump (all mutations go
  through buffers(); FOUND re-checks the generation with a fence).
- Ruling 3 parallelism + group atomicity: change -> pool::all -> 8 threads under one per-group
  remapping_in; notices by the caller under PHYSICAL+stripes. Could not break the
  already-done-stronger claim or construct a reader gap under the per-group guard.
- Ruling 5 numbers: take_spinning doc verbatim (6 ms hold, 44-53 ms wait, ~1,100 takes 5-20 us);
  vice-tay:120 is exclusive HOLD; LOOSE/BUFFERS sites have no waited() hook. Could not refute the
  hold-vs-wait distinction or the counter absence.
- Ruling 9 idempotence: MappingRanges bit OR, Guards Blocks bitset, Shown per-address Vec, no _many
  functions. Could not find a live double-count; the Bug A fixture is correctly hypothetical.
- 2b lock order: could not construct a deadlock from the mode conversion alone (no copied->LOOSE
  edge; spans/stale_pages/in_place_let_go sequential; window_use copied leaf-only).
- 2c must-fails: both injected races (let_go handout, in_place re-scan) CAN fail against a
  blind-remove/blind-key variant; the re-verify discipline is the correct fix and matches
  loose_ticketed's existing re-check (`:11215`).
- Baseline integrity: HEAD 8c2ad1e, clean; all cited test names exist at the cited lines
  (xmem.rs:3175/3338/3395/3435/3531/3594/3712); the design's re-citations of MAX-FREEZE-LOCK-1's
  old snapshot lines to baseline (PHYSICAL 959, GUARDS 3299, etc.) are accurate.

## 4. What I did NOT check (left UNKNOWN, U_Lim)

- Shop steady-state LOOSE/BUFFERS ms WAITED/frame: no counters today; the count stage settles it.
  Until then the Fix 2 prize is UNKNOWN, not zero.
- JOURNAL leaf status (never held across GUARDS / GUARDS never across JOURNAL): not re-verified
  (design 9.4). Not needed for 2b/2c/4; needed for a future "changes split".
- The pre-existing place_for-publication-vs-remap race (ruling 7 context): not measured; out of
  this port's scope; 2c does not fix it and must not claim to.
- stripes>1 / entry_burst=2 / D2 prize at the shop: unmeasured (design 9.5/9.6/9.7). No behaviour
  arm builds from this document.
- Whether the judged release exe enables diagnostics: decides which read-only sites run at all
  (design 9.2); P1-4 requires the count to state and split this.

## 5. Contract map check (rule ids, own words)

- MEM-A14 (replacement; NULL unmaps; reservation stays) + WT-A14 (SILENT concurrent visibility,
  bounded came_back 2 ms / 1 s, `watch.rs:6785/6799`): Fix 3 keeps the per-group outer guard over
  parallel ops; per-run split inside a group rejected. KEPT. The design's "MEM-A14 replacement
  atomic from the title's view" is our stricter reading (title wins); the axiom itself gives no
  atomicity statement (WT-A14 SILENT), so the per-group guard is a host choice that keeps the
  title-visible behaviour, counted first. Correct as the design frames it.
- MEM-A16/A19 (aliases one page's bytes; run coalescing per-entry): Bug A control folds
  (block,count), never merges a boundary count once; not live today. KEPT (control written).
- MEM-A22/A23 (page-mapping copy GPU timeline; pool stays mapped): D3 per-range PHYSICAL is
  host-side, kit SILENT on host watch; counted. SILENT (host).
- WT-A19/A20 (journal duty; kernel write window): Fix 2 touches LOOSE/BUFFERS host tables, not the
  journal; no note delayed. KEPT.
- PB-9 (mapping serialized; lock order acyclic): 2b/2c/4 add no new edge; ascending stripe
  acquisition preserved; calls=stripes mapping for a future D2 needs the corrections in P1-5.
  KEPT for this port.
- PB-7 (home alive until last retire): 2c re-verifies strong_count==1 + references==1 under write
  before removal. KEPT.
- PB-13 (H_Lim, GPU DMA bypasses CPU dirty bit): untouched. The only H_Lim.
- PB-18 (source epoch / flight snapshot): untouched; 2c must not free a shadow a flight still reads
  (PB-7 covers). KEPT.
- PB-1..4 (backing identity, generation, stale invalidation): 2b keeps BUFFERS_CHANGED bumping only
  on real mutation; read-only callers must not invalidate. KEPT (extent_does_not_invalidate_found).
- Host table lock modes / stripes default / entry_burst default / crash probe: host choices, no
  console guarantee; count first; byte-identical when off; sign-off only if title-visible timing
  changes (WT-A14 SILENT). SILENT (host).

No H_Lim claimed anywhere in this refute. Every kill is I_Lim or U_Lim. THEIRS' deltas are THEIRS.
