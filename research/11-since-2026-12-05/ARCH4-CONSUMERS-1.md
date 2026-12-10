# ARCH4-CONSUMERS-1 (Opus 5.5, architecture; no game launched)

Continues ARCH4-SEMANTIC-1 (census `VICTORY_SEM_CENSUS`). Worktree `W\build-arch4-consumers`, branch `max/arch4-consumers` from local `integration` b95f76714.
Commits: aeca4d74a (attribution), 89db83dc5 (reservation-flags dimension). Queued on the merge train: "queued: max/arch4-consumers 89db83dc5 (owner ARCH4-CONSUMERS-1)".
Labels: MEASURED (run 20261206-100655 victory.log: 188 census lines, 137 steady; exe 9469b4eb7, FAST + SEM_CENSUS=1, camera NOT pinned), CODE (read in this worktree), KIT (GDKX 10.0.26100.9661), CONTRACT (rule id), GUESS.

## Verdict table

| question | verdict | label |
|---|---|---|
| `refresh title->copy` MB by class | **TRUSTWORTHY** as a byte count, classed by the ASKED address's own reservation (not by other views of the page) | CODE + MEASURED |
| `fetch of shader writes` | **TRUSTWORTHY** | CODE |
| operations per frame (map/unmap/create/...) | **TRUSTWORTHY** (counted at the HLE calls) | CODE |
| `shader-write declarations` 19.7 GB/frame | **OVER-COUNT BY CONSTRUCTION**: summed per bound UAV per draw/dispatch, before the per-list dedupe; root views declared "to the end of the copy"; placed (heap twin / in-place) copies counted although they declare nothing to the copy-back | CODE + MEASURED |
| "GPU writes the creation did not predict: into gpu-ro 311 MB" | **NOT a MEM-A30 finding.** Declared-range overlap with the heap twin's gpu-ro parts, through placed copies. Not a write. | CODE + MEASURED (per-site split: next run) |
| "into cpu-only 236 MB" | a declared RANGE (exactly 236.41 MB every steady second), through the copy-back path; the fetch of cpu-only bytes is 0.00, so no write evidence | MEASURED; site NOT MEASURED |
| (1) redundant copying | **OPEN**: decided by the consumers line (section 4 gives the decision rule) | - |
| (2) wrong classification | **UNLIKELY for the asked address** (kit flags + code). One stale route: a title `VirtualProtect` to GPU bits is not hooked (U_Lim). The new reservation-flags dimension separates XMEM_CPU from graphics reservations classed cpu-only | KIT + CODE |
| (3) aliased access | **LIKELY in shape**: 14.55 of 14.63 MB lie under views of physical pages; UMA-HOT-GATE-1 finds the other views of those pages are texture views. The consumer itself is NOT MEASURED until the next census run | MEASURED (shape) |

## 1. Contract first: what "cpu-only" means on the console

- KIT `[kit-ref:0c95a724]` (XMemFlags table): `XMEM_CPU` (0x1) = memory "[REDACTED: kit quote]"; `XMEM_GRAPHICS` (0x3) / `_32BIT_ADDRESS` (0x7) are mapped into the GPU's page tables; `PAGE_GRAPHICS_NOACCESS` (0x800) = not accessible on the GPU. CONTRACT MEM-A1 (graphics commits are in the GPU page tables), MEM-A3 (a graphics allocation must carry one GPU protection).
- The title's big CPU pool is protection 0x4 with flags 0x21 = XMEM_CPU | XMEM_MAPPABLE (MAX-GDKX-TRACKING-1 census). So **no console GPU access ever goes through a cpu-only address**.
- The GPU CAN reach the same bytes through another mapping of the same physical page (MEM-A16: many views, the same bytes; MEM-A15: a mapping takes the reservation's protection; MEM-A17: same cache mode for all). So the bytes may be GPU data; the ADDRESS is not a GPU address.
- SILENT: what the GPU does with an access to an address that is not in its page tables (fault / zero / hang: not stated). A title that binds such an address breaks MEM-A3 / the flags rule.
- Consequence for routing: a host copy made AT a cpu-only address can only be justified by (a) the bytes being read through a GPU-visible view whose copy we did not make (aliasing, case 3), or (b) our own layer choosing that address (case 1 if nothing consumes it).

## 2. Part A: where the class comes from, and what can be trusted

### Class of a byte (CODE)
- `semcensus::classify` (semcensus.rs) -> `memclass::pieces` -> `memclass::of_protection(protect)` (memclass.rs:84). The record is written by `memclass::title_memory_protection` (memclass.rs:133) from the HLE `XMemVirtualAlloc` (victory-hle xmem.rs:289, 313, 400, 474), placeholder parts included.
- `XMemMapPhysicalPages` writes NO class record (xmem.rs:2505; `map` 3363 calls `title_memory_remapped` + `title_memory_view` only). The class of a view is the class of its reservation, which is the console's rule too (MEM-A15). So a re-map cannot make the class stale.
- Free: `title_memory_protection_freed` (memclass.rs:180) cuts the record on release; a decommit keeps it (cache mode stays with the reservation, MEM-A8). Not stale.
- Stale route that exists: the title's `VirtualProtect` with GPU bits (MEM-A10 allows it) is not hooked by the HLE (no export in victory-hle; MAX-UNIFIEDBACK-1 "Gap compared with #3838"). U_Lim whether this title does it.
- Classification quirk: `of_protection(0x801)` (GPU no-access placeholder, flags 0x3) = cpu-only. Correct by protection (the GPU cannot access it), but it is a GRAPHICS reservation. The new dimension "the asked address's reservation said" separates it.
- **Which view's class (MAX / UMA-HOT-GATE-1 question)**: the census classes the ASKED address, i.e. the address of the host copy being refreshed (view B in UMA-HOT-GATE-1's terms). Not A's, not the other views'. The new view dimension reports the class of EVERY other address that shows the same physical page.
- Census cache (semcensus.rs `classify`): keyed by (range, memclass generation, buffers generation, census generation); any record change misses it. Not stale.

### What "shader-write declarations" counts (CODE)
- Site: `Shadow::gpu_writes` (shadow.rs, census call BEFORE `if self.place.is_some() { return }`), called per bound UAV per draw / dispatch: `draw.rs` `readable` (descriptor UAV, the view's own range), `root_uav` `ready` (len = `s.left(a)`: "a root view has no size: ... all that is left of the title's buffer"), card steps, place copies, memory.rs.
- The list dedupes declarations (`HostList::defer_gpu_write`, `gpu_written` set) AFTER the census has counted: the census sums every draw's declaration.
- Placed copies (heap twin, in place) are counted though they declare nothing to the copy-back (they return early; `heap_twin::gpu_wrote` counts them).
- MEASURED on the same line second: unified_back's own counter `declared [... gpu-ro 0.00 ...]` (it sees only the non-placed path), while the census says gpu-ro 311.43. The heap twin line says `shader writes declared on the twin 60.5 (1917.11 MB, ro: must be 0)`, the twin heap has 38 MB of gpu-ro parts (offsets 0..0x2600000: protections 0x1004, 0x1404, 0x8404; the 38 MB shader-visible descriptor heaps lie in them). So the 311 MB/frame are declared ranges on placed twin copies that overlap the gpu-ro parts; a declaration is "may write", not a write.
- Medians over 137 steady lines (spread p10..p90): declarations 20320 MB (17964..23758), gpu-ro 311.43 (311.43..317.86), cpu-only 236.41 (225.67..236.41).

### Trust table
| figure | trust | why |
|---|---|---|
| refresh MB by class, `told before` %, `under views` | as is | one count per take, classed by the asked address |
| fetch MB by class | as is | |
| operations per frame | as is | |
| declarations MB, "did not predict" MB | NOT as a write amount | per-call sum, unsized ranges, placed copies included. The consumers line now prints the union over the report, the placed / declared split and "ranges that START in gpu-ro" |

## 3. Part B: consumers of the 14.6 MB (attribution built; numbers need one census run)

MEASURED today (medians, 137 steady lines, camera moving): refresh 20.90 MB/frame (17.82..23.60), cpu-only 15.61 (13.05..18.16), under views 15.56 (12.95..17.73). No existing counter names a consumer: the census counts at the take, which is deferred from the ask (`Shadow::refresh` -> `HostList::defer_refresh` -> `Step::Refresh`, executed at submission on several paths).

### Built (count only, `VICTORY_SEM_CENSUS=1`, default off; off = one load per hook, `#[track_caller]` added to `Shadow::refresh`, `HostList::defer_refresh`, `Shadow::gpu_writes`)
New line, after the census line: `semantic census consumers (VICTORY_SEM_CENSUS=1, count only; ARCH4-CONSUMERS-1): positive control FOUND (planted 15, found 15); refresh title->copy attributed X MB/frame of Y counted, unaccounted 0.000 MB/frame (must be 0); ...` then per class:
- **by ask site**: the file:line of the `refresh` call (or `heap buffer views (aside pass)`), last ask per 64 KiB block before the take; `no ask recorded` is its own category;
- **extent**: asked & inside the title buffer the ask starts in / asked & outside it (padding around the resource) / asked where no title buffer starts (raw or texture memory, windows) / taken outside the block's last ask / no ask recorded; plus "from asks that reach the copy's end" (unsized root views);
- **views of the same physical page**: not under a view / this view only / also shown only at CPU-only or unrecorded addresses / also shown at a gpu-ro, wc, noncoherent, coherent or uncached address / more views than looked at (64 looked);
- **copy kind**: copy / window / placed;
- **the asked address's reservation said**: XMEM_CPU / graphics flags + GPU no-access / graphics flags + GPU access / other / no XMem call recorded;
- every dimension prints its own `unaccounted` (class total minus the dimension's sum).
Declarations part: placed vs declared MB (gpu-ro of each), gpu-ro bytes of ranges that START in gpu-ro, distinct ranges and their union over the report (gpu-ro, cpu-only), top 10 sites.
Granularity stated: an ask is linked to a take by 64 KiB block, last ask wins; the reservation dimension reads the record at each piece's first byte.

### Tests (targeted, through the lock; NOT check.py)
`cargo test -p victory-gpu --lib -- semcensus:: --test-threads=1`: **`test result: ok. 16 passed; 0 failed`** (10 old + 6 new), log `W\logs\arch4-consumers-tests.log`.
- planted case per extent, view and reservation category (`the_positive_control_finds_every_planted_category`; the same `self_check` runs at every report and prints FOUND / MISSED);
- every dimension sums to the total across blocks and classes;
- wired end to end on the real records (memclass + inplace views + ask + take): a cpu-only (0x4 / 0x21) page also shown at a WC address lands in "also shown at a wc address", its sibling in "this view only", the ask's site and extents, reservation XMEM_CPU, unaccounted 0.000;
- declarations: placed vs declared, gpu-ro start, union counts a repeat once.
- Mutation (must fail): padding counted as resource bytes (`Some(_) => X_RES`): 3 tests FAILED (`an_ask_cuts...`, `positive_control...`, `a_taken_cpu_only...`), log `W\logs\arch4-consumers-mut.log`; reverted.

## 4. Part C: verdict per possibility and the decision rule for the next run

| possibility | what the consumers line must show for it | verdict now |
|---|---|---|
| (1) redundant: cpu-only bytes in over-broad ranges | cpu-only bytes with reservation `XMEM_CPU` AND views `this view only` / `only CPU-only addresses` (no GPU-visible mapping of the bytes exists: no console GPU access can read them, KIT XMEM_CPU + MEM-A16), or extent `padding` / `outside the last ask` | OPEN |
| (2) wrong class | reservation `graphics flags ...` for cpu-only bytes (0x801 placeholders, or a VirtualProtect we did not see) | UNLIKELY (CODE/KIT), measured next run |
| (3) aliased | cpu-only bytes with views `also shown at a wc / noncoherent / ... address`: the GPU reads these bytes on the console through that other view; our copy sits at the CPU address | LIKELY in shape (MEASURED 14.55 under views; UMA-HOT-GATE-1: other views are texture views) |
The ask site then names the consumer kind (draw.rs `readable` = descriptor views, draw.rs `prepare_for` = vertex/index, `root_uav` / `root_view` = root views, `execute_indirect` = indirect args, place.rs = copy source / destination, memory.rs = by-address / ray-tracing structures, hostrt/build.rs = RT builds, `heap buffer views (aside pass)`).

For MAX's UMA-HOT-GATE-1 question (are the ~256 guard cycles/frame on aliased blocks removable with the refresh?): if the B-side asks are case (1) (no GPU-visible view, or padding), removing the ask also removes B's protected-branch covering, so A is no longer re-armed through `cover_armed` / `alias_note` (watch.rs ~5686-5717): the guard cycles on those blocks go with it, cheaper than an alias bypass. If case (3), the bytes are consumed (texture views over the same pages): the refresh is NOT redundant, and the route change is to refresh through the GPU-visible view's copy once, not to drop it. Which one: the next run's views dimension, per site.

### Removal design: written only as a conditional (do NOT build; to independent refute first)
Only if the run shows a named share S of cpu-only bytes with reservation `XMEM_CPU` and views `this view only` / `only CPU-only addresses`:
- **Rule** (`VICTORY_CPU_ONLY_SKIP`, default off): at `HostList::defer_refresh`, a range (or its 64 KiB blocks) whose class is cpu-only, whose reservation said XMEM_CPU, and none of whose physical pages is shown at a GPU-visible address is not refreshed.
- **What disappears**: the take bytes S; the write-watch / guard askings over those blocks at that ask; the protected-branch covering of the block's other views (the alias re-arm), the stale-run search and bookkeeping for them.
- **Contract**: KIT XMEM_CPU ("[REDACTED: kit quote]"), MEM-A1 / MEM-A3 (only graphics memory is in the GPU page tables), MEM-A16 (the same bytes at another view: the condition checks there is no GPU-visible one), MEM-A15. What a GPU does at an address outside its page tables: SILENT; the skip leaves our copy stale there, which a conforming title cannot observe. Stricter design rule of ours kept: no title-visible byte changes (refresh is host-side only).
- **Must-fail tests**: (a) a cpu-only XMEM_CPU range shown only there: with the switch on, no take (fails if the rule is not wired); (b) the same range, page also shown at a WC address: MUST still be refreshed (fails if the rule ignores other views); (c) a graphics reservation with protection 0x4 / 0x801 (classed cpu-only): MUST be refreshed (fails if the rule keys on class alone); (d) a GPU-visible view mapped later (`title_memory_view`): the block is marked stale and refreshed whole at its next ask.
- **Demotion**: per block, any new view of the page at a GPU-visible address, any VirtualProtect seen, or any refused ask from a site that binds it as a GPU view (counted `skipped asks by site`) ends the skip for that block for good and marks it stale. Counted on the consumers line; `skipped` MB must equal the measured S.
- Success is ms/frame against FAST (CONDUCTOR "Cheapest valid route"), not MB avoided.

## 5. What the next census run must read (MAX runs it; FAST + `VICTORY_SEM_CENSUS=1`, pinned pose, 10-20 steady s)
1. `semantic census consumers (...): positive control FOUND (planted 15, found 15)`; `MISSED` = discard the line.
2. `refresh title->copy attributed X MB/frame of Y counted, unaccounted 0.000 MB/frame (must be 0)`; X == Y; `asks recorded since start` > 0 (else the ask hook was not reached: every site reads `no ask recorded`).
3. `[cpu-only] ~15 MB/frame: by ask site [...]` (the consumers, with shares), `extent [...]`, `views of the same physical page [...]` (the case decider: `this view only` / `only CPU-only` = case 1 candidate; `also shown at a wc|noncoherent|... address` = case 3), `copy kind [...]`, `the asked address's reservation said [...]` (graphics flags = case 2). Each `(unaccounted 0.000)`.
4. Declarations: `on placed copies P MB/frame (gpu-ro ~311)`, `declared D (gpu-ro ~0)`; `gpu-ro bytes of ranges that START in gpu-ro`; `their union ... gpu-ro G MB`. Expected by CODE: gpu-ro on placed copies ~311 and on declared ~0 (then MEM-A30 is not in question); the cpu-only 236 MB by site.
Not verified: no game run of this build; per-block linkage of ask and take is "last ask" (stated).

## Sources used
graphify-kit (XMem / physical pages / memory access nodes; then the kit pages [kit-ref:0c95a724] flags table and [kit-ref:d132d0a4], own words), graphify-code not used beyond the earlier census node map (the call sites were read directly in this worktree because the snapshot predates the census commits), graphify-notes not queried (the relevant notes were named in the brief and MAX's message and read directly: ARCH4-SEMANTIC-1, UMA-POSITIVE-2, UMA-HOT-GATE-1, MAX-GDKX-TRACKING-1, MAX-UNIFIEDBACK-1). Exa: not used (no driver / D3D12-on-PC question; the question is console memory contract + our code). Contracts: MEM-A1, A3, A6, A8, A10, A13..A17, A22, A26, A29, A30; LD-A1.
