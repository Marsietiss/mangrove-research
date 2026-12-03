# MAX-FREEZE-LOCK-1: who holds the title's map calls, and the smallest fix

Read-only work, 2026-11-29 (PC clock about 22:30). Code read at `627caf6c5` (= `02257a00f` + freeze counters) in `build-exp-freezecounters` (not changed). Run `20261129-214227` (`freezerun-20261129-213123`): `victory.log` with ANSI stripped, `env.txt`, `dstorage-freeze.log` `M` lines. Kit: GDKX 10.0.26100.9661 (2026.10), unpack `[kit-dir:52e6d8ab]`. Kit rules are in my own words with paths only. `build-exp-freezeholder` was not touched.

Switches that matter in this run (env.txt): `MAPPING_STRIPES=16` (striped ticket lock, not the legacy RwLock), `MAP_THREADS=1`, `GUARD_OUTSIDE=1`, `LAZY_LAND=1`, `TILE_LISTS=both`, `TEXTURE_NO_WAIT=1` (first_wait on), `GUARD_TELLS_TEXTURES=1`. Live: `refresh_batch=0`, `refresh_lockless=0`, `guard_lock_split=0`.

## 0. Two corrections to FREEZE-RUN-214227, from the logs
1. **The `M` line's "lock wait" is the wait for xmem's view table `PHYSICAL`** (`xmem.rs:839`; `costed.waited` is set right after `physical()`, `xmem.rs:1362-1365` and `1601-1604`). It is not the GPU-side mapping lock. That lock (stripes, `watch/mapping.rs`) stayed quiet: the always-on `mapping lock:` line read 0.05-0.06 ms a frame in windows A and B.
2. **The `M` columns tell what the PHYSICAL holder was doing.** The columns are calls, pages, ms total, longest, lock-wait sum, alias calls/ms, then unmap, split, map and commit calls/ms:

| Freeze | M second | calls | ms total | longest | lock-wait sum | CopyPageMappings calls / ms | unmap ms | map ms | Reading |
|---|---|---|---|---|---|---|---|---|---|
| B | 19:57:57 | 97 | 8,940 | 4,465 | 4,464 | 6 / 1 | 1 | 1 | One call waited 4.46 s. Another (the holder) spent about 4.47 s **inside** a mapping call, with no PHYSICAL wait and **no host-call time**. |
| C1 | 19:59:45 | 5,107 | 6,668 | 3,235 | 3,297 | 176 / 64 | 28 | 28 | Same pattern. |
| C2 | 19:59:50 | 148 | 10,063 | 5,088 | 4,968 | 3 / 2 | 3 | 0 | Same pattern. |
| D | 20:00:05 | 527 | 1,784 | 1,757 | 1,758 | **29 / 1,742** | **1,740 (467 calls)** | 3 | The holder was a **CopyPageMappings batch inside `UnmapViewOfFile2`**: kernel time under PHYSICAL. |

So in B, C1 and C2 the holder sat in the part of a mapping call that runs under PHYSICAL and the write stripes but outside host calls. That part is the per-view **notices** to the GPU side, and each notice takes the guards' lock. In the same seconds:
- The longest "write-watch asking" was 4,465.0 ms (B) and 5,090.5 ms (C2). The longest copy refresh was 4,465.01 / 5,090.76 ms, and one DirectStorage request ran 5,074 ms. The asking timer also covers `guard()` for view memory (`watch.rs:1102-1113` calls `slow(us)`), and `guard()` takes the guards' lock (`guards_timed`/`settled`). The DirectStorage write goes `pages_written` → `kernel_will_write` → `writing` → `guards_timed` + `settled` (`watch.rs:3614-3633`). **All three line up to the millisecond with the stuck mapping call, so they wait on the same thing: the guards' lock (GUARDS, `watch.rs:2113`).**
- Freeze A: texture refreshes 2,958 ms, of which 2,956.5 ms was "asking the write watch and the guards". The guards' lock summed 32.6 s over 654 takes. PHYSICAL was not involved.
- Freeze sampler in all 0-frame seconds: no `push_lock(28)`, `virtual_memory(18)` or `page_in(9)` waiters, faults/s 0-3, 3-6 threads running. Whatever finally holds things up is **running (most likely inside a kernel memory call) or sitting in an untimed user wait**, not paging.

Chain for B/C: **[root R holds GUARDS for 1.7-5 s, or keeps out one sleeping waiter that long] → mapping call H (holds PHYSICAL + write stripes) waits for GUARDS in its notices → the title's streaming `XMemMapPhysicalPages` waits for PHYSICAL.** Title write faults, DirectStorage writes and copy refreshes wait on GUARDS directly.
Chain for D: **a CopyPageMappings batch holds PHYSICAL across 467 host unmaps that took 1.74 s → the title's map call waits.**

## 1. Static holder hunt

### PHYSICAL (`xmem.rs:839`, Mutex). Takers: `XMemMapPhysicalPages` 1362, `map_alias` 1514, `map_aliases` 1546 (coalesced: **one hold for the whole batch**) and 1571 (per 64-page group), `scatter` 1601. All are counted (`Costed`).
Held across:
- the write-stripe wait `title_memory_remapping_in` (`watch.rs:4014-4022` → `mapping.rs:117` condvar). The stripes' readers are in-place reads: `texture.rs:1031` `fill_plane`, `1467-1487` refresh (try first with NO_WAIT), `texback.rs:218/416` (reading + `TICKETS` + tiling + title write), `draw.rs:5276`, `land.rs:624`, `card_steps.rs:1280`, `xmem.rs:2659`. **Not the holder in this run**: stripe waits were 0.05 ms/frame.
- host calls: `UnmapViewOfFile2` `xmem.rs:2121`, `MapViewOfFile3` / placeholder split `xmem.rs:1983/1966`, commit `VirtualAlloc` `xmem.rs:2027`. On a refused commit, `trim_spare_all` (SPARE lock, `host.rs:2708`). **This is freeze D.**
- notices, per view hit (`unmap` `xmem.rs:2087-2132`, `map` `1946-1962`):
  - `title_memory_splitting` → GUARDS (`watch.rs:3809`)
  - `title_memory_unmapping` → `lazy::freed` (16 slot **write** locks, `lazy.rs:871+`), `texback::remapped` (TICKETS, `texback.rs:179`), `title_memory_changed` → `descriptor::host::remapped` (REMAPPED), `tile_lists::let_go` (RANGES), `inplace::views_gone` (VIEWS write), **GUARDS** (`watch.rs:4283`)
  - `title_memory_remapped` → `title_memory_changed` again → **GUARDS** + `open` → `VirtualProtect` under GUARDS
  - `title_memory_view` → VIEWS write, then `views_mapped` → **GUARDS** (`watch.rs:3791`)
  - `Remapping::drop` → GUARDS (`watch.rs:3856`)

  That is **2-4 GUARDS takes per view**, all made while PHYSICAL is held. **This is freezes B, C1 and C2.**

### GUARDS (`watch.rs:2113`, Mutex taken by `take_spinning`, unfair). What a holder can block on:
| Site | Under GUARDS | Can it take seconds? |
|---|---|---|
| `title_memory_freed` `watch.rs:4199` (title `VirtualFree` `xmem.rs:2246-2250`, `XMemFree` `xmem.rs:593`, `shadow.rs:6903`) | With `len == 0` (whole allocation): `allocation_end` (`watch.rs:4244`) is a **VirtualQuery walk region by region to the allocation's end**, at `watch.rs:4224-4229`. Then `open` over the whole range (VirtualProtect). | **Yes, unbounded.** O(regions). Guarded or view memory is cut into 64 KiB regions (tens of thousands), and each query also walks PTEs. CPU time in the kernel, so the thread shows as running with no fault: **this fits the sampler.** No counter covers it. **Top suspect for A/B/C.** |
| fault handler `on_write` `watch.rs:4385` | `open` → `unguard` → VirtualProtect per block, `lazy::guardable`/`keep_ahead` (lazy slot **read** locks plus VirtualProtect), `inplace::pages_of` (VIEWS read) for aliased blocks | Per block it is short. It turns long only if the kernel's VM calls are slow. The asking line's "changing protections" read 7-9 ms a frame in A and B, so **less likely**. |
| `title_memory_changed` 4283 / `title_memory_remapped` | `open` (VirtualProtect); the `wait_opening` loop is off with split=0 | As above |
| `guard()` 2780/2808/2864/2900 | `settled` waits on the ARMED condvar with the lock let go. With other views or no GUARD_OUTSIDE: `protect_here`/`cover` VirtualProtect and VIEWS read | Short; ARMED waits are not counted as guards' waits |
| `writing`/`kernel_writing` 3619/3660 | `open`, then `settled` (ARMED) | Short under the lock. The ARMED wait is outside it, but it holds back the DirectStorage worker. |
| `views_mapped` 3791, `title_memory_splitting` 3809, `Arming::arm` 3103, `publish` 1688, `title_memory_allocated` 1770, `look_at_holes` 1788/1802, `title_memory_written` 3759, `came_back` 3953 | Bit work and `open`/`unguard` | Short |

### Lock pairs that can chain
- **PHYSICAL → stripes(W) → {TICKETS, lazy slots(W), RANGES, VIEWS(W)} → GUARDS**: the mapping path. Any slow GUARDS holder stalls every title map call through PHYSICAL. *Measured (B/C).*
- **PHYSICAL → kernel unmap/map (CopyPageMappings batch, one hold for N ranges)**. *Measured (D).*
- stripes(R) → TICKETS → (title write faults) → GUARDS: `texback::land_with` `texback.rs:416-470`. Same order as the mapping path, so no cycle. It can still hold up a writer on the same stripes.
- **GUARDS → lazy slot(R)** (`unguard` → `lazy::guardable`/`keep_ahead`, `lazy.rs:760-800`) **vs lazy slot(W) → safecopy fault → watch handler → GUARDS** (`lazy.rs:650-675`; `on_write` takes `guards()`). This is a lock-order inversion. It would deadlock for good rather than freeze for seconds. **Latent bug, low rank for these freezes.**
- `change_done` (`watch.rs:3913-3932`) spins and sleeps up to 1 s, and `again_after_change` calls it up to 4 times (≤4 s). Callers: `host.rs:13013/13264`, `land.rs:669`, `shadow.rs:2848`, `came_back`. It holds no lock of ours, but it is a 4 s wait waiting to happen if CHANGES stays odd. Parity only means "a change is under way" while remaps are serialized. They are now, by PHYSICAL, except `shadow.rs:2996` and `xmem.rs:359/377`.
- Starvation: `take_spinning` (`watch.rs:2146+`) plus the unfair std Mutex. A sleeping waiter can lose to spinners again and again. That fits "takes go on (699 a frame in B) while one waiter waits seconds", and a holder that is not on the CPU.

### Ranked candidates for "holder blocked, not paging, for seconds"
1. **A slow host memory call made while holding one of our locks.** (a) `title_memory_freed` whole-allocation `allocation_end` walk under GUARDS, `watch.rs:4224-4229` → `4244-4264` (B/C/A; no counter, fits the sampler). (b) CopyPageMappings `UnmapViewOfFile2` under PHYSICAL, `xmem.rs:1546-1552` → `2121` (D, **measured** 1,740 ms).
2. **The mapping notices take GUARDS 2-4 times per view while PHYSICAL is held** (`xmem.rs:2087-2132`, `1946-1962`; `watch.rs:3809/4283/3791/3856`). This turns any GUARDS delay into a title map-call stall (B/C, **measured**: holder inside the call with ~0 host-call time).
3. **A GUARDS waiter starved by spinning takers** (`watch.rs:2129-2175`).
4. TICKETS held across a whole texback landing (`texback.rs:416-470`) and the lazy slot write locks in `lazy::freed` under PHYSICAL. Both are bounded by other threads' copy work.
5. The lazy/GUARDS inversion (a deadlock risk, not this freeze).

The freezeholder build's stacks settle 1a vs 2 vs 3 in one run: look for the GUARDS holder's frame in `allocation_end`/`VirtualQuery`, or no holder with one starved waiter.

## 2. Kit contract (GDKX 10.0.26100.9661; paths under `[kit-docs-root]/`)
- **Map/unmap:** `XMemMapPhysicalPages` maps 64 KiB pages into an `XMEM_MAPPABLE` 64K/2M reservation. It replaces whatever was mapped there (an implicit unmap), a null array decommits, and it returns the address or null (`[kit-ref:e9704767]`). Nothing there says it waits on other threads. It is a synchronous CPU call, and the title assumes the pages are there when it returns.
- **Scatter:** parallel arrays, a null entry unmaps that address. The OS defers its per-CPU-page work to the end of a group when the addresses in one 2 MiB window come in ascending order (`[kit-ref:c3d7fb71]`). So the console batches TLB work per 2 MiB window. We make one host view per page, with up to 4 host calls each.
- **CopyPageMappingsX/BatchX:** these change [REDACTED: kit text]**, on graphics and DMA queues only (`[kit-ref:bce6fe3c]`, `...batchx.md`). **On the console the calling thread only queues work and never waits on page-table changes.** Ours does all of it at once on the title's thread under PHYSICAL (`queue.rs:1283-1335` → `xmem.rs:1537`). That is freeze D: a CPU-side stall the console cannot have.
- **Costs:** the costly cases are a cache-type change (TLB plus cache flush) and coalescing for large pages. A plain remap is not listed (`[kit-ref:1c3fa798]`, Expensive Operations; extends GDKX-FREEZE-1). Pages are 64 KiB units. A page may be mapped more than once with different protections, but not with different cache types. One call cannot span two separate reservations (`[kit-ref:d132d0a4]`, physical pages section).
- **Virtual alloc/protect:** 64K/2M allocations get their pages at the call, and no first-touch fault ever stalls (GDKX-FREEZE-1 Q1, same pages). The kit has no write-watch or guard idea: protection changes are rare title actions, not 100,000 a second.
- **Streaming queue:** completion is FIFO per queue, real-time priority has Win32-like latency, and a full queue blocks or spins the caller (GDKX-FREEZE-1 Q2: `[kit-ref:b64c0f08]`, `[kit-ref:ab0d5992]`, `[kit-ref:c3ca3a34]`). The kit documents only two blocking waits: a full DS queue and the fence spin. **So the title expects map calls in microseconds and stream writes in milliseconds, and none of our locks has a kit counterpart.**
- Not in the kit: anything about concurrent map calls racing other threads' access. The OS serializes them internally, and cheaply.

## 3. Design: `map_decouple` (live switch, `VICTORY_MAP_DECOUPLE`, default 0)
Every new branch is behind one check of the switch per call. With 0, the old code runs as it is now, byte-identical.

**D1. The free walk leaves the guards' lock** (`watch.rs:4182-4240`). Compute `allocation_end(at, at)` once, before `guards()`. The pre-lock `tile_lists` branch already does this walk. Pass the result in. Only the freeing thread changes that allocation, so its extent cannot move meanwhile. About 15 lines.

**D2. Stripes first, PHYSICAL short, the guards' lock taken twice per call instead of 2-4 times per view** (`xmem.rs` mapping calls; `watch.rs` batch notices).
- Peek PHYSICAL for `changing_ranges` and let it go. Take the write stripes. Take PHYSICAL again and recompute. If the stripe set grew, let everything go and retry with the union (after 2 tries, all stripes). Holding the stripes makes our ranges' view entries stable: any change that cuts our views must hold the same stripes. From then on PHYSICAL guards only the map structure and `holes`.
- Under PHYSICAL: plan the views hit, then let PHYSICAL go. **Before batch** (stripes only): `title_memory_splitting_many` + `title_memory_unmapping_many`, one GUARDS take. **Under PHYSICAL:** host calls and table changes as now, with the notices recorded instead of made. **After batch** (stripes only): `title_memory_remapped_many` + views, one GUARDS take.
- Different views have different 64 KiB blocks, so order between views does not matter. Within a view, before → host call → after is kept.
- PHYSICAL is never held across a GUARDS wait or a stripe wait.
- Concurrent remaps on disjoint stripes now really overlap. So, with the switch on:
  - CHANGES parity is replaced by an in-flight count plus a generation (`watch.rs:3864`, `3899-3932`).
  - `Remapping::drop` removes only its own `Guards::changing` entries instead of `clear()` (`watch.rs:3855-3857`). With overlap, `clear()` would drop another remap's blocks: a stale-guard bug.

About 150 lines in xmem.rs and 110 in watch.rs.

**D3. CopyPageMappings takes PHYSICAL per range** (`xmem.rs:1546-1552`), with the stripes held for the whole batch, so the title's own map calls run between ranges. A D-type wait shrinks from one 467-unmap batch to one range. About 20 lines.

**D4. Urgent guards' takers:** a thread-local "urgent" flag set in the title map calls' notice takes and in `kernel_will_write`/`kernel_writing` (DirectStorage). While an urgent waiter exists, other `take_spinning` callers skip their spin and yield (at most 1 ms). This fixes starvation (candidate 3) without a fair lock. About 30 lines.

**Stop-rule note (structural limit):** the notices must run under GUARDS before the call returns. Clean/protected state that lock-free readers (`PUBLISHED`, `PROTECTED`) trust must be cleared before a page becomes writable. Without that, writes are lost (HANDOFF-GUARDLOCK safety). So **D2 alone cannot make a title map call free of GUARDS.** It only stops one call's GUARDS wait from blocking *other* map calls through PHYSICAL. Only D1/D4, or a fix at the true GUARDS holder, shortens the GUARDS wait itself. Making notices lock-free (queued and drained by the next GUARDS taker) conflicts with `guard()`'s arming outside the lock (`disturbed` is only visible under GUARDS), so I did not propose it.

**Size:** about 330 lines of code plus about 300 lines of tests (xmem.rs ~180, watch.rs ~140, perf/modmenu switch ~10).

### Targeted unit tests
- `watch`: `whole_free_walks_outside_the_guards` (a test hook in `allocation_end` checks that `GUARDS.try_lock()` succeeds from another thread during the walk).
- `watch`: `batched_notices_match_per_view_notices`. Random view sets; compare `protected`/`clean`/`absent`/`aliased`/`disturbed`/`changing`, `PUBLISHED` and `PROTECTED` after the `_many` calls against the old per-view sequence.
- `watch`: `overlapping_remaps_keep_the_change_under_way_until_both_end`. With old parity this fails after the first drop.
- `watch`: `a_remap_drop_keeps_another_remaps_changing_blocks`.
- `watch`: `an_urgent_taker_is_not_starved_by_spinners`. 8 threads hammer `guards()`; the urgent taker's maximum wait is under 5 ms over 1,000 takes.
- `xmem`: `title_map_waits_no_physical_behind_a_call_stuck_in_its_notices`. The test holds GUARDS; call A on stripe 1 blocks in its notices; call B on stripe 2 has `costed.waited` under 10 ms. B then waits in GUARDS, which is honest about D2's limit.
- `xmem`: `stripes_first_retries_when_a_view_grows_meanwhile` (extend `texture/remap_tests.rs`: no in-place read sees the gap).
- `xmem`: `copy_page_mappings_lets_a_title_map_run_between_ranges` (a hook sleeps 50 ms per range's unmap; a title map on another stripe finishes first).
- `xmem`: `decouple_off_keeps_the_old_order` (a scripted map/unmap/scatter/alias sequence: same host-call log and final table, on vs off; off has the old lock order).
- Then the existing guard stress trio ×500, `remap_tests`, `land/tests`, the xmem tests, and the full victory-gpu suite in a gap with no queued runs.

### Proof in one game run (same save, live flips off/on/off, about 3 min each; freezes came every 1-3 min after 19:57)
- **Freeze counters:** the number of seconds with `0 frames`. Pass: on ≤ half of off over equal time.
- **`dstorage` `M` lines:** column 4 (longest call) and column 5 (lock-wait sum). Pass with on: longest < 200 ms and lock wait < 50 ms in every second. Columns 7-8 vs 9-10 show whether a D-type unmap stall still lands inside a CopyPageMappings call.
- **`guards' lock per frame, all threads: N takes waited X ms`:** a sum over ~1 s; seconds above 1,000 ms should drop.
- **`write-watch askings of a millisecond or more ... the longest asking`** and **`refreshes of copies ... (the longest X ms)`:** these victims of GUARDS should fall below 100 ms.
- **New line (on only):** `map decouple per 5 s: calls, PHYSICAL wait max/sum, stripes wait max, notice guards takes/wait max, whole frees walked outside the guards N / longest walk ms, urgent waits max`. **The longest walk ms says whether D1 hit the holder:** a walk in the seconds range means it did.
- If 0-frame seconds and guards' sums stay as they are with on, the GUARDS root is elsewhere. Then the freezeholder stacks name it, and D2 is still worth keeping for D-type stalls.
