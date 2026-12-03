# FOX-FREEZE-1 — port of the MIT-0 freeze/VAD stack (patches 01 + 09 + PROCESS_MEMORY), 2026-12-02

Source: `readmet3xt-lab/foxhound#413` (procotos-art), MIT-0 / public domain — open reuse, adapt freely,
no credit needed. Saved as `W/FOXHOUND-413.md` and `W/FOXHOUND-413-MINE.md`. Their base `e1251c31`
(Team Green / NVIDIA line), patches 01 `guard_sharded_vp_stripe` (gist `1dd2cdb5…`) and 09
`lock_trim_watch_bury_desc` (gist `ad6d247c…`). Our base: `exp/exp2-patches` `e9129ed77`; worktree
`W/build-fox-freeze`, branch `max/fox-freeze`. Their rig: Ryzen 7 5700X (8C) + RTX 5080; ours: 9950X3D
(16C). Every number in their doc is theirs [T] until re-measured here (NOT run yet; MAX gates the game).

## Switches (all default OFF; off = byte-identical old path)

| switch | values | default | what it does |
|---|---|---|---|
| `VICTORY_GUARD_SHARDED` | 0/1 (diagnostics build: live via `VICTORY_AB`) | **0** | Protection changes made outside `GUARDS` take one of 64 address-striped 4 MiB locks (`VP_STRIPE`), ascending index. Also arms runs with other views outside the lock (the alias path `VICTORY_ALIAS_PROTECT_UNLOCKED` normally leaves under `GUARDS`). A mapping/free takes **all** stripes before `GUARDS`. |
| `VICTORY_LOCK_TRIM` | 0/1 (live via `VICTORY_AB`) | **0** | (a) `title_memory_written` skips `lock_vp_all()`+`guards()` when neither `PROTECTED` nor the new `ARMING` bitmap marks a block of its range; (b) 64 cache-line-padded retirement shards, each with a lock-free `AtomicU64` oldest watermark that `bury` reads to skip a shard with nothing due. |
| `VICTORY_PROCESS_MEMORY` | — | — | **N/A on this tree.** Their patch disables a 5 s/thread `VirtualQuery` walk of the whole address space (`procmem.rs`). `e9129ed77` has no `procmem.rs` (`git ls-tree`) and no periodic address-space walk: every `VirtualQuery` call site (`rg -n VirtualQuery crates/`) is a bounded per-range query on a call path, none on a timer. Nothing to turn off; adding a storm only to disable it would be wrong. (Confirm with the board: `PROCESS_MEMORY` is absent from our tree — WORKBOARD 16:51.) |

If `VICTORY_GUARD_OUTSIDE=1` is also set, it keeps working as before; `VICTORY_GUARD_SHARDED=1`
implies the outside path for all runs (with stripes), so A/B it alone, with `GUARD_OUTSIDE` unset.

## Adapted vs re-derived (our tree differs from their base)

Re-derived, not blind-applied:

- **We already had the outside-lock machinery** (`VICTORY_GUARD_OUTSIDE`, `Arming`, `OPENING`,
  `settle_arming`, `ALIAS_ARMINGS`) from fxceless #1315 / `port_guard`; their 01 is written against a
  base where `guard()` holds `GUARDS` across `VirtualProtect`/`VirtualQuery`/`elsewhere_in`. So patch 01
  became: (i) the stripe lock around every protection change the outside path already makes
  (`Arming::arm`'s `set`), (ii) the outside path for alias runs under this switch, (iii) the
  `lock_vp_all()` barrier before `GUARDS` at the mapping/free entry points, (iv) making
  `armed_and_opened`/`title_memory_freed` wait for **every** arming (not just alias armings) when the
  switch is on, since now every arming is out-of-lock.
- **No `soft_runs`/`get_soft`/`elsewhere_in` in our tree** (their base API): their `protect_here_striped`
  phase structure does not exist here; our `Arming` already notes clean under `GUARDS` and defers the
  change, with `disturbed`/`settle` for openings. The stripe lock is the part that was missing.
- **Retirement was already 16 sharded** with a batch (`RetiredBatch`, `merge_retired`, the grave thread
  in `host/burial.rs`) — not their single-shard base. We raised it to 64, added the `oldest` watermark
  beside each shard (parallel `RETIRED_OLDEST` array so `Shard = Mutex<VecDeque<…>>` and `burial.rs`
  stay unchanged), maintained it under the shard lock on every push/merge/drain, and read it lock-free
  in `bury_lagged` only when `VICTORY_LOCK_TRIM` is on.
- **`release_dynamic` already batches** (per heap, chunks of 16) and `draw.rs` already passes the whole
  slice; patch 09's `release_dynamic_batch` is redundant here. Their `take_prelude_lists` overflow fix is
  a micro-optimization only; not ported (no behaviour change claimed).
- **`title_memory_written`** in our tree opens guarded blocks (`VICTORY_PAGE_WRITES` bit 1, default on);
  the fast path checks `PROTECTED || ARMING` and skips only when neither can make it open anything.

## Contract map (rule id -> what this does -> kept / SILENT / unproven + its test)

| rule | what the change does | verdict | test |
|---|---|---|---|
| **MEM-A16 / WT-A9** (one physical page at many addresses; a store through any is the same bytes) | Stripes only *serialize* protection changes; they never select which views are armed. `cover_armed` still arms every view `elsewhere` reports before `settle_arming` marks a block clean; `lock_vp_range` covers every stripe a run touches, so a guarded range is never split. | **KEPT** | `watch::a_range_across_two_stripes_is_guarded_at_both` (guards 2 blocks 4 MiB apart, both views read-only, a write to each seen by its asking); existing `a_write_through_another_view_is_reported_at_the_guarded_one` |
| **WT-A1** (a title thread may write committed writable memory with no fault) | Unchanged on the title's own writable memory. Our read-only guards still fault and the VEH handler still opens them; stripes do not change the handler's refusal or opening. | **KEPT** | existing `a_lone_guarded_block_opens_alone`; `the_lock_trim_fast_path_does_not_skip_a_block_being_armed` |
| **WT-A14** (SILENT: what a title thread sees at an address a mapping call replaces/unmaps at that moment) | The mapping/free entry points take all stripes before `GUARDS` (no outside protection change is in flight), and with the switch on `title_memory_changed`/`title_memory_freed` wait for every arming of the range. This narrows our own window; the console is silent, so this is our duty, not a promise. | **SILENT — improved, still ours to measure** | `armed_and_opened` wait path (no dedicated test; see risks) |
| **MEM-A14 / MEM-A21** (mapping replaces; freeing views is documented only for the API's own rules) | A free/unmap cannot land on memory being made read-only: stripes + arming waits; `title_memory_unmapping` still marks disturbed blocks so a settled arming makes them writable again. | **KEPT (our bookkeeping); console SILENT on concurrent access** | existing freed/unmapping tests; not changed in shape |
| **WT-A7** (the title owns write-watch on its ranges) | `writing`/`kernel_writing` take all stripes before `GUARDS`, then `settled` waits for armings; the write-watch call itself and its results are unchanged. | **KEPT** | existing write-watch tests |
| **WT-A26** (SILENT: VEH handlers, guard pages, a title setting protections) | This whole mechanism lives here; the change is internal ordering only. | **SILENT — measured, not promised** | unit tests below |

Lock order: `VP_STRIPE` (ascending) -> `GUARDS`; no stripe is taken with `GUARDS` held. This is the same
order the mapping paths already relied on; it is not yet added to `docs/LOCK_ORDER.md` (owed).

## Must-fail controls (each fails if the mechanism is removed)

1. `watch::a_range_across_two_stripes_is_guarded_at_both` — a range across two 4 MiB stripes must be
   guarded whole and a write to each stripe seen. Fails if a stripe is skipped/split (the second block
   stays writable, its write unseen).
2. `watch::the_lock_trim_fast_path_does_not_skip_a_block_being_armed` — a block with `PROTECTED` clear
   but `ARMING` set (an arming whose change failed before its notes settled) must still be opened by
   `title_memory_written`. Fails if the fast path looks at `PROTECTED` alone.
3. `host::a_shard_whose_oldest_has_not_finished_is_left_alone` — the watermark skips only shards with
   nothing due and drops exactly what a lock-every-shard bury would.
4. `host::a_wrong_watermark_would_hold_a_due_entry` — the **negative control**: a watermark stored too
   high (as a push that forgot to lower it would leave it) skips a due entry and nothing is dropped;
   the live path recomputes it after every push and drain. Shows the skip is not blind.

## Tests / check

See the handback line below (filled from `tools/check.py`). Targeted tests:
`cargo test -p victory-gpu watch::` and `host::retired_watermark_tests`.

## How to measure (prepared, NOT run)

`tools-ab/exp-foxfreeze-shop-256.json` and `tools-ab/exp-foxfreeze-heavy-256.json`: 256 lists, the
0.4.5-exp2 launcher settings, `VICTORY_AB=20,VICTORY_GUARD_SHARDED,VICTORY_LOCK_TRIM` (bit0 sharded,
bit1 lock-trim; first window all off), recorder on, beside2 stop fields. Judge `A/B phase` lines at
matched draws and the 5 s `split_lock_wait_ms` / `split_write_watch_ms` / `preparing_ms` lines. Their
`refreshes -41.6 %`, `ww_ask -45.5 %`, `sub_lock -50 %` are [T] 8C — re-measure on our 16C.

## Not checked / risks (for the independent review)

- The **arming-start window**: an asking that noted a run under `GUARDS` and then waits for a stripe
  while a mapping change takes all stripes. Our mapping paths wait for `g.arming` when sharded, so the
  arming is settled before the memory changes; this argument, not a test, is what stands behind
  WT-A14. The reviewer should attack it (and the `title_memory_freed` early return when `noted` is
  empty).
- `lock_vp_all()` is 64 uncontended mutex takes on each write-watch/mapping call when the switch is on;
  their rig measured the net win, ours is unmeasured. If our 16C contends less on `GUARDS`, the stripe
  cost may outweigh the win — the A/B above decides.
- `VICTORY_GUARD_SHARDED` and `VICTORY_LOCK_TRIM` interact (a sharded run arms/un-arms faster); the
  A/B measures all four combinations.
- The two switch reads are `#[cfg(feature = "diagnostics")]`-aware (`crate::ab::pick`); in a release
  build they are a `OnceLock` on the env var. No live switching outside diagnostics builds.
- Not ported: `PROCESS_MEMORY` (absent), `take_prelude_lists` (cosmetic), their `release_dynamic_batch`
  (ours already batched).