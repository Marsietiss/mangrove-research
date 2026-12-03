# POOL-COUNT-BUILD-1: the upload pool census, stage 1 (count only)

Build sub-agent handback, 2026-12-02. Branch `max/ringbook`, worktree `build-ringbook`
(base head `20ab44597`). Commit: `71b06a266`. Count only: nothing the
title sees, maps, copies, asks or lands changes. Stage 2 (host-open, mode S) is NOT built
(both refutes: DO NOT BUILD as costed, I_Lim cost/risk; parked, not an impossibility).

Design: `RING-POOL-HOST-DESIGN-1.md` section 5 stage 1. Refutes incorporated:
`RING-POOL-HOST-REFUTE-A.md` (contract/data loss) and `RING-POOL-HOST-REFUTE-B.md`
(cost/evidence/can-fail), both verdict COUNT ONLY.

Sources used before reading files by hand: graphify-notes (upload pool / placeholder /
alias give-back / positive control -> the lowprivate history, S3-ASK-LOOP, the read
census), graphify-code (XMemMapPhysicalPages, lowprivate make/back/clear, SHOWN,
placeonion, copystat, readcensus, ringbook). graphify-kit through the contract files
that cite the kit pages (W `docs/contracts/` MEM, WT, CP, GX, LD; repo
`docs/contracts/zero-copy.md` PB-1..23); no kit page re-walked, every rule used is already
kit-cited there. Exa: NOT connected this session (reported, not worked around); the
question is our own substrate and counters, all local, no driver/web fact needed. Code
read in build-ringbook at head 20ab44597 (the graph snapshot src-current predates it, so
the hook bodies were read in the worktree).

## The switch

| name | kind | values | default | off behaviour |
|---|---|---|---|---|
| `VICTORY_POOL_COUNT` | launch (read once) | 0 / 1 | 0 | byte-identical old path: every hook reads `on()` first and returns; the book is empty, no counter moves |

Declared with `victory_core::launch_var!` in `placepool.rs` (the switch index scan picks
it up). No live switch, no mod-menu row, no control-port write. The existing
placeonion/ring-host/garlic gates are untouched (kept, default off).

## What is counted (new `crates/victory-gpu/src/placepool.rs`)

A census book (`RwLock<BTreeMap<u64, Arc<Res>>>`, empty unless the switch booked one) of
the pool reservations of the noted shape: a fresh 64 KiB placeholder (no commit), 32-bit
graphics, 16 to 512 MiB (the same shape `xmem::lowprivate::reserved` notes). Each
reservation records its address, length, site RVA, protection asked, and its pieces
(offset, length, protection, memory class, allow_uav, GPU-RO). Per-reservation counters
are atomic, so attribution takes only a read lock to find the reservation.

Global counters (the periodic line, every 10 s from the submitting thread's sweep):
- reservations booked / not-pool refusals; pieces / orphan pieces (a split outside every
  pool is an orphan, not a pool piece).
- mapping calls into the pool: calls, pages, and the class split same / new / alias /
  unmap / remap; alias pages (the decisive rate).
- page-mapping copies: from pool (a pool page shown elsewhere) / to pool; scatter calls.
- DirectStorage writes into pool pages (count, bytes); freed pool pages.
- guard write faults at pool addresses (the gross fault share).
- asking GROSS: ms, MB, runs, walks; and the run-split RESIDUAL = runs - walks (the
  kernel calls beyond the one walk a single allocation would make).
- copies (count, MB, ms), whole copies (count, MB), compares (count, MB, MB put back).
- our CPU reads of pool bytes BY KIND (refresh / send / compare / land / copy-run /
  consumer), reads and MB each.
- the in-game positive control pass / fail.

Each reservation is printed with its piece list (the ring piece at offset 0xb00000, len
0x1b00000, GPU-RO, no UAV, appears there) and its own counts.

## Gross vs residual (refute B P0-1, the double count made visible)

The arm this census runs in already has `LOW_PRIVATE_WATCH=1` + `LOW_L0_DMA=1` +
`ASK_FLUSH=1`: guards inside the pool are already gone (private write-watched runs), the
ring copy is already ~0 (L0), and asking is already coalesced per reservation per flush.
So the gross guard / asking / ring-copy totals are ALREADY banked there. The line prints
the gross asking (ms / MB / runs / walks) AND the run-split residual (runs - walks)
separately, labelled "the one-allocation delta, NOT the gross". The residual is the only
part the one-allocation change would add beyond the banked arm: the per-run split inside
each coalesced walk (about 200 fewer kernel calls a frame, unmeasured), not the 2-5 ms
the design first estimated. The guard fault count is the gross share against the shipped
view path; in the private arm it is near zero, and the line says so by being near zero
(with the positive control proving the counter is not blind).

## The hooks (every one behind `on()`, count only)

Runtime (`crates/victory-hle/src/modules/xmem.rs`):
- `XMemVirtualAlloc` fresh placeholder reservation -> `pool_reservation` (shape, size,
  site RVA via `title_site_rva`).
- `XMemVirtualAlloc` `MEM_REPLACE_PLACEHOLDER` split branch -> `pool_piece_split`
  (offset, protection, class, allow_uav, GPU-RO).
- `XMemMapPhysicalPages` -> `pool_map_census` before any fast path (so `map_kept` and the
  private same path are counted too): classifies same / new / alias / unmap / remap from
  the views, the private runs and `SHOWN.at` (a page shown at an address other than the
  target is an alias). Reads under the locks already held (PHYSICAL -> PAGES -> SHOWN);
  changes nothing.
- `scatter` (the side-by-side group path) -> `pool_scatter_event` (targets in pool, pages
  shown elsewhere). The per-page scatter fallback goes through `XMemMapPhysicalPages`,
  so it is counted by the map census (no double count).
- `map_alias` (single) and `map_aliases` (batch) -> `pool_alias_event` (source in pool =
  the decisive alias, target in pool). The batch counts its ranges once and its fallback
  calls `map_alias_uncounted`, so no double count.
- `pages_written` (DirectStorage by page) -> `pool_ds_write` for each shown pool address.
- `XMemFreePhysicalPages` -> `pool_free_event` (pages shown in the pool, counted before
  removal).

GPU side:
- `watch.rs` write-fault handler -> `placepool::guard_fault` (beside the ring book hook).
- `watch/lowprivate.rs` `by_allocation` -> `placepool::asking` / `asking_res` (the pool
  runs asked in each walk, their bytes and the walk's ns; the run-split residual).
- `copystat.rs` `range` / `whole` / `compared` -> `placepool::copy` / `whole` / `compare`
  (these run in the diagnostics build, which the count exe is).
- `readcensus.rs` `record` -> `placepool::note_read` by kind (the one funnel every read
  entry point calls); `with_kind` arms under `POOL_COUNT` too so the kind is tagged even
  with the read census's own kind switches off. `Kind::bit` made `pub(crate)`.
- `host.rs` sweep -> `placepool::tick` (the one-shot control, then the periodic line).

## Positive controls (refute B P1-6, refute A P1-4)

- M23 (the decisive one): a deliberately aliased pool page increments the alias counter
  (`a_deliberately_aliased_pool_page_is_counted`).
- One-home coverage per entry point, each with a control
  (`every_entry_point_has_a_positive_control`): map / map_kept (Same), scatter, map_alias
  source + target, DS by page, free, guard, asking, copy, whole, compare, read by kind. A
  known event of each kind moves its own counter.
- In-game one-shot control (`run_control`, fired once from the first tick): books a
  synthetic control reservation, fires one known event of each kind, checks each
  per-reservation counter moved (isolated from the real pools, so concurrent real events
  cannot spoil the check), then subtracts the control's own contribution from the globals
  and drops it. The line reports control pass / fail; a zero without it proves nothing.
  Unit tests `the_positive_control_moves_every_counter_and_subtracts_itself` and
  `a_real_pool_after_the_control_keeps_its_counts` prove it does not pollute the totals.

## Must-fail tests (in `placepool.rs`)

- `with_the_switch_off_nothing_is_booked_or_counted` (M22): off, nothing booked, no
  counter moves. MUST FAIL if the gate is gone or the default changes.
- `a_non_pool_reservation_is_not_counted_as_pool`: a commit, a non-32-bit, a non-graphics
  and a wrong-size reservation are all refused; only the pool shape is booked.
- `the_pool_shape_is_the_noted_reservation_shape`: the shape gate itself.
- `a_deliberately_aliased_pool_page_is_counted` (M23): the alias counter.
- `a_piece_split_records_its_class_uav_and_gpu_ro`: the ring piece GPU-RO / no UAV; a
  cached piece UAV / not GPU-RO; an orphan piece outside the pool.
- `each_mapping_class_counts_in_its_own_slot`: same / new / unmap / remap; a call outside
  the pool is not counted.
- `the_residual_is_the_run_split_not_the_gross`: residual = runs - walks < gross runs.
- `reads_are_counted_by_kind`: a refresh read and a consumer read land in their own slots;
  a read outside the pool is not counted.

Tests run: placepool tests alone via the lock (`cargo test -p victory-gpu --lib
placepool:: -- --test-threads=1`): 11 passed, 0 failed. check.py groups (which do not
cover placepool) ran with the switch at its default off, confirming the old path intact.
check.py vs base `4030004c9`:
`- 19:33 CHECK build-ringbook 20ab44597+dirty vs base 4030004c9: unified_back 6/0; keep_left 0/0; shadow 121/0; inplace 15/0; replan 23/0; lock 159/0; smoke 336/0; card_steps 24/0; foxcopyup 4/0; NO NEW FAILURES; log check-logs\20261202-192802-build-ringbook.log`

## Refute findings answered in this build

- B P0-1 (double count): gross and run-split residual printed separately, labelled. The
  census does not claim the banked guard/asking/ring-copy as a new win.
- B P1-1 (asking per walk not per frame): the residual is runs - walks (per flush), the
  gross ns/bytes are the walk's, not multiplied into a fake per-frame saving.
- B P1-2 / P1-3 (guard / compare already banked or arm-dependent): the guard count is the
  gross share at pool addresses (near zero in the private arm); compare/land counted from
  `copystat::compared` as the arm runs it (UNIFIED_BACK=0 keeps landings), not assumed away.
- B P1-6 / A P1-4 (positive controls, one-home coverage): per-entry-point controls + the
  in-game one-shot control above.
- A P2-8 (print the real piece list): the line prints each reservation's actual pieces,
  not a guessed count.
- A P1-5 / B P1-4 (alias rate decides give-back): the alias rate (map alias pages,
  page-mapping copies from pool, scatter aliases) is the decisive output; stage 2 is gated
  on it (not built here).

## Limitations (labelled, hard rule)

- I_Lim: cost attribution is per-reservation (the pool), with the piece list printed;
  per-piece cost granularity is a later refinement, not needed for the alias rate or the
  run-split residual.
- I_Lim: the guard count is write faults at pool addresses (the gross share), not only
  faults our guards opened; in the private arm there are no guards there, so it is near
  zero. The positive control proves the counter fires.
- U_Lim: the alias / unmap rate in our title build, the pool's share of preparing, and
  the run-split residual's ms are unmeasured until the count run. This build only counts.
- The read census by kind reuses the read-census funnel (`record`); a read entry point
  that does not call `record` is not counted (the known entry points do).

## Not done (parked, not impossibility)

Stage 2 (host-open one block, mode S) and stage 3 (sharing / mode P) are NOT built. Both
refutes' P0s stand against stage 2 as costed (mode S L0 copy consumed at execution, not a
snapshot; give-back cannot restore a placeholder from a RESERVE|COMMIT region; the 5 s
let-go wait; the 2-5 ms double count). I_Lim cost/risk, parked. MAX merges, reviews the
diff independently, reads it, then gates the count run.

## Handback

- Branch `max/ringbook`, commit `71b06a266`, worktree `build-ringbook` (target separate
  from build-zc-public, untouched).
- Switch: `VICTORY_POOL_COUNT` (launch, default 0, off = byte-identical).
- Note: this file. One WORKBOARD line prefixed `MAX-POOLCOUNT`.
- No exe, no game run, no push. Disk: freed the worktree's rebuildable incremental cache
  to keep C: above 20 GB before building.
