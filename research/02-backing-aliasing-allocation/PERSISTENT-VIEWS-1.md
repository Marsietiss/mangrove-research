# PERSISTENT-VIEWS-1: keep views mapped, never map/unmap — scoping against the MEM rules (12-02, read-only)

Research/design only: no crate edits, no build, no game, no run. Labels on every claim: **KIT** (GDKX 10.0.26100.9661, own words, page named), **CODE** (read in `build-freeze-fix` 4c950a77c), **MEASURED** (run folders on disk, this machine), **EXA** (Microsoft docs / web), **GUESS**.

Sources actually used: the code graph (`graphify-code query_graph` "who calls XMemMapPhysicalPages / map_alias / map_aliases": the snapshot is 11-30, lines differ, `XMemMapPhysicalPages` at 1522 there = 1813 here; every line below was checked in the worktree); the kit graph (`graphify-kit query_graph` on XMemMapPhysicalPages: nodes only, no prose — the prose came from `[kit-dir:1d19cff9]`, reworded); the notes graph (search found `MAX-FREEZE-LOCK-1`, `FREEZE-CYCLE-1`, `SECTION-MB-1`, `ZEROCOPY-SECTION-HOLDER`, and a sibling switch name `VICTORY_XMEM_PERSISTENT_VIEW` in `SCOUT-INTEL.md:2430/2451`); Exa MCP down, so native WebFetch on Microsoft Learn (MapViewOfFile3, UnmapViewOfFile2, VirtualFree) — the search engine returned nothing usable on kernel internals, so the "walk" mechanism is UNPROVEN by Exa (stated as such, not glossed).

## 0. Verdict first

**DO NOT BUILD persistent views as the freeze fix.** The idea cannot remove the *map* half of a change (a page that changes must be bound at the title's address by a kernel call; a view can only be replaced after it is unmapped), it unbounds the view count per section — the one quantity the three-arm run shows is the multiplier — and its "never unmap" form makes a stale view of pages that have since been freed and handed out again (silent corruption, LD-A2 class). The measured lever (section sizing) already attacks the multiplier; the *wait* side it does not fix is attacked by sharding our own views' lock, not by persistence. One narrow variant survives on paper (deferred unmap drained on a helper, flushed at remap/free/VirtualFree); its prize is the unmap share of changed pages only, and the M line below measures whether that share exists before anyone builds it.

## 1. What the kit guarantees about view lifetime (KIT; MEM rule ids)

| Rule | What the console promises (own words) | Consequence for this idea |
|---|---|---|
| MEM-A14 | A map over an already mapped range replaces what was there; a NULL page list unmaps; the address reservation stays. (MPP :: [section redacted] | The title's map and its NULL unmap are both defined; after either, the address range is still the title's reserved, mappable range. |
| MEM-A16 | The same physical page may be mapped at many addresses; all show the same bytes. (MPP :: [section redacted] | Keeping one address bound longer than the title asked is a *different* alias set, not a different page — no rule against it by itself. |
| MEM-A17 | All mappings of one page must use the same cache attributes. (MPP :: [section redacted] | Unchanged by any level here (we map everything PAGE_READWRITE). |
| MEM-A20 | `XMemFreePhysicalPages` returns TRUE when all pages are freed, else FALSE with the count. (FPP :: [section redacted] | Freeing must succeed and the numbers must be reusable at once — independent of views. |
| MEM-A21 | **SILENT**: what happens to views still mapped when their pages are freed, and to a CPU access through such a view. (FPP and MPP say nothing) | The kit neither forbids nor licenses "view outlives the pages". A SILENT rule is not a licence: title-visible behaviour here must be counted and would need the user's sign-off. |
| MEM-A9 | Memory reserved by `XMemVirtualAlloc` is released with `VirtualFree`; decommit keeps the reservation. (VA :: [section redacted] | The title's release of a reservation must still work — no view of ours may be inside it at that moment. |
| MEM-A33 | **SILENT**: what a title can learn of how its memory is backed (type reported by a query, allocation base, region size, a second view) other than through the calls above. (VQ :: [section redacted] | A query can see `State`/`Protect`/`RegionSize`; the kit does not say a layer may not differ, but the difference is observable. |

The kit page's own example order is: unmap both regions, then free the page numbers, then release the reservations (KIT, MPP :: [section redacted] ; nothing describes it either.

Also KIT, and it matters for every host argument below: the Game OS memory model is stated to work like the Windows memory system (SMP :: [section redacted] 

## 2. What must still happen on the title's unmap and free — and why persistence is bounded by it

Four things are forced, in this order of hardness:

1. **The address must stop showing the old pages when the title maps something else there** (MEM-A14, KIT). On the host this is structural, not a choice: `MapViewOfFile3(MEM_REPLACE_PLACEHOLDER)` requires `BaseAddress` and `ViewSize` to match a *placeholder* exactly (EXA, MapViewOfFile3 :: MEM_REPLACE_PLACEHOLDER), and `UnmapViewOfFile2(MEM_PRESERVE_PLACEHOLDER)` is the only documented way back to one (EXA, UnmapViewOfFile2 :: MEM_PRESERVE_PLACEHOLDER). A mapped view is therefore not replaceable in place: **every changed page costs one unmap plus one map, whatever the view's age.** (CODE: `map` 2570 → `show` 2602 does split+`MapViewOfFile3`; `unmap` 2711 does `UnmapViewOfFile2` and remaps the parts outside the range.)
2. **The pages become free numbers at once** (MEM-A20; CODE: `XMemFreePhysicalPages` 1180 removes numbers from the table and drops the slices, returns 1). With `VICTORY_PAGE_RECYCLE=1` (set in the freeze runs) the numbers are handed out again. A view of those pages that outlives the free would then alias a *new* owner's pages.
3. **The reservation must come back to a placeholder** so the next map at that address works (host, above) — and our `holes` table (CODE 765, used at `map` 2571) is exactly the memory of which placeholders we own.
4. **The title's `VirtualFree(MEM_RELEASE)` of the reservation must still succeed** (MEM-A9). CODE: `title_virtual_free` 2870 forwards to the host and does *not* unmap; today's invariant is that the title unmaps first, as the kit's example does. A view kept past the title's NULL unmap would sit inside a range the title may release next — and the host would be asked to release a range with a view in it (EXA, VirtualFree :: MEM_RELEASE decommits then releases committed pages; a mapped section view is not a page state the release path documents. GUESS: it fails or leaves the view; unproven, and nothing we can build should rely on it).

**Answer to "is keeping a view mapped legal?"** It is not forbidden by MEM (A14 defines the replace, A21 is SILENT on views at free), but it is observable in three ways the kit does say exist: the bytes at the address (a stale read succeeds where the console faults — A14's "decommit"), `XMemVirtualQuery`'s `State`/`Protect`/`RegionSize` (MEM-A33 SILENT, fields exist), and address reuse (A16: the alias set is wrong once the pages belong to someone else). The first two are title-visible SILENT; the third is a data-loss hazard, not a timing one.

## 3. What breaks if we never unmap (ranked; each labelled)

1. **Stale alias over reallocated pages → silent corruption** (CODE + MEM-A16/A20). Page numbers are recycled in the runs we measure (`VICTORY_PAGE_RECYCLE=1`); a kept view of page 0x10_0004 after `XMemFreePhysicalPages` shows the same bytes as whoever gets that number next. A title write through the unmapped address (legal: it is its own reservation) lands in another allocation. On the console that write faults (decommit). This is the death of "never unmap" and it is a **CONTRACT** death, not a host limit.
2. **`XMemVirtualQuery` lies about freed memory** (CODE 301 + MEM-A33 SILENT). Our query is `VirtualQueryEx` passed through, with `State == MEM_COMMIT` mapped to the GRAPHICS flag; only the BVH builder calls it (CODE comment at 297-300). A kept view turns "reserved, no storage" into "committed, graphics" for a range the title released — the one caller would treat freed memory as graphics memory. Title-visible; SILENT is not a licence.
3. **Memory and section lifetime** (host). A view keeps the section alive past `CloseHandle` (CODE 746 comment; EXA, views hold the section), and its pages stay committed. GUESS: with ~100k views of one page (CODE comment 1717-1723) the steady commit charge moves into the GBs and the "2 GB free of 32 GB" runs get worse; unmeasured.
4. **Views per section only grows** (MEASURED, section 5). Persistence keeps every historical view until an eviction; the three-arm run prices views-per-section as the multiplier. An LRU caps it but then needs a bound to evict against — i.e. it becomes (a) with extra bookkeeping.
5. **No saving on the half that matters.** A title remap at the same address must unmap our view first (section 2.1). The measured churn is remap-shaped (CODE 1717: "the title maps a page into its pool and then has the GPU map it into its tiled heap"; MEASURED 1-22k calls/s).
6. **`MapViewOfFile3` error 87 / exact-size placeholders** (EXA). A kept view of a different size than the next placeholder is a split call, not a saving; the only place error 87 bites today is the *part* path (#4425: decommit under an open part is refused) — unrelated to views but the same rule of thumb: a host object open on a range blocks some operations on it.

## 4. The design levels

### (a) Lazy / batched unmap (defer the `UnmapViewOfFile2`, coalesce)
Where: in `unmap` 2711 the kernel call, not the bookkeeping, is deferred; the bookkeeping (views map, `shown`, `holes`) must still change at once or `slice_at`/`changing_ranges` lie.

- **Prize**: the unmap half of the syscalls on changed pages that are *never remapped* (trim/decommit), plus moving those calls off the title's thread. It cannot touch the map half (section 2.1). Upper bound = unmap+split share of syscall time in the worst seconds — measured below, not yet attributed.
- **Contract**: A14 is kept only if the resolved state is "the address shows what the last call asked" at every point the title can observe. Between the title's NULL map and the deferred unmap the address still shows the old pages → a title read returns bytes instead of faulting (SILENT A21/A14 gap, counted, sign-off if it is ever non-zero in a conforming title). A deferred view over freed numbers is the same corruption as section 3.1 unless the deferral is flushed by `XMemFreePhysicalPages` for the numbers shown — so the flush set is: map at that address, free of a page shown there, `VirtualFree` of the reservation, shutdown.
- **Host limit**: the flush at `VirtualFree` puts the unmap back on the title's thread at free time; the flush at the next map is the same call count. The only real saving is for addresses that are unmap-only. GUESS: smaller than the unmap share of the M table because most unmaps are followed by a map (CODE 1717).
- **Must-fail control**: (1) title NULL map, then read the address: on the console this faults; with deferral on, a probe must record the read and the test must show the old bytes *were* visible (the defect exists, counted); with deferral off the same probe must see a placeholder (the control). (2) free the page numbers after a NULL map, allocate again, write through the old address, assert the new owner's bytes are intact — must fail if the flush is missing. (3) `VirtualFree` of the reservation with a deferred view → the free must succeed (host), else the level is void.

### (b) Persistent views with an LRU eviction
- **Prize**: none over (a) for the map half; the eviction runs add their own unmaps.
- **Contract**: dies at section 3.1 (stale alias over recycled numbers, MEM-A16/A20 → LD-A2 class loss) and 3.2 (query). Even with a perfect LRU, an address the title unmapped and then touched before eviction is a divergence.
- **Host**: worse direction — views/section grows between evictions, and views/section is the measured multiplier (section 5).
- **Must-fail control**: the same as (a)(1)+(2) plus a write through an evicted-then-reused page. **Verdict: CONTRACT death; do not build.** The sibling fork's `VICTORY_XMEM_PERSISTENT_VIEW=1` (SCOUT-INTEL.md:2430, FX PR #231 / #872) is a switch name only here — upstream is not readable, so what it persists is unverified; any port must be re-implemented by idea behind our own switch.

### (c) Keep views but make the call not walk the list (the RB-tree idea, adapted to Windows)
The wineserver patch (ReVIctory) makes a *user-space* list lookup O(log n); on Windows the equivalent bookkeeping is in the kernel, so there is nothing user-mode to replace. EXA: no source found for a per-section view-list walk in NT; the one open MM we could read (ReactOS ARM3) tracks views through per-page reverse maps and VAD trees, not a per-section list (ReactOS `ntoskrnl/mm/section.c`, read; no `NumberOfViews` list, no unmap-by-walk in the excerpt) — so **the "walk the section's view list" mechanism is UNPROVEN; it is the collaborator's and SECTION-MB-1's GUESS.** What survives in user mode:
- **(c1) Section sizing** — measured; the only lever that has moved the single-hold number (section 5). What it really buys (fewer views *and* fewer PTE pages *and* more per-section locks) is not separated.
- **(c2) Shard our own views' lock (`PHYSICAL`, CODE 917 — one global mutex).** A slow kernel call in any section blocks *every* mapping thread, and every copy batch. MEASURED: the worst *wait* barely moves with section size (786 → 696 → 810 ms across unset/2/64) while the worst *hold* falls 30x — the queue, not the hold, is what the title feels. Sharding by section confines a slow call to threads touching that section. Contract: none (internal). Host: none. Must-fail control: thread A sleeps in a slowed call for section S (test hook `RANGE_SLEEP` exists, 1787) while thread B maps section T; B's wait must stay under 5 ms with sharding on and must show the full sleep with it off.
- **(c3) Fewer syscalls per change** — `lean` (1724) and `holes` already skip split and commit in steady state (CODE); the M table prices what is left.
- **(c4) Give the GPU its own page directory** so `CopyPageMappings` need not create CPU views at the destination at all (that view is the known MEM-A22 deviation: the console's call does not touch CPU page tables). This is the only design that removes a whole class of views, and it is a different, larger piece of work (the read path is address-based) — out of scope here, recorded so it is not lost.

## 5. Against `SECTION_MB=2` (measured, same arm style, same scene)

Three-arm run 12-01 (folders `rel045-dev2-check/section-{unset,2,64}`): worst second per arm, from the `map decouple=3` line (per-take holds at level 3):

| arm | worst single hold | worst wait | worst second's shape |
|---|---|---|---|
| unset | **4412 ms** | 786 ms (1543 ms in the worst second on disk: 20:51:40, 3085 calls, 41 batches / 857 ranges) | waits grow with no single culprit |
| `SECTION_MB=2` | **147 ms** | 696 ms | 9476 takes, 54 batches / 4088 ranges |
| `SECTION_MB=64` | **440 ms** | 810 ms | 2 batches / 432 ranges, one hold 390 ms |

Read: section size scales the *hold* ~30x between unset and 2 MiB, and barely touches the *wait*; the 390 ms hold at =64 with only 432 ranges says one kernel call is still capable of hundreds of ms when its section is large. **Persistent views do not beat this: they are dominated (they cannot touch the map half), and they do not complement it (they push views/section the wrong way). The only persistence-shaped thing that complements =2 is (c2), which is our lock, not the views.**

Freeze stalls (freeze_holder, "no frame begun for ~2015 ms"): unset raise3 5 in 7 min (16:55-17:00Z), unset cullrb 4 in 10 min (17:12-17:18Z); `SECTION_MB=2` freezebatch 1 in 40 min (18:46:33Z) — and in that =2 run every mapping hold in the preceding seconds was ≤ 3.5 ms with 163-187 ms/s summed in title calls, i.e. **a 2 s freeze happened with the mapping churn already small.** Two consequences: (i) =2 reduces stalls, it does not remove them (the board's "0 stall headlines" is one window, not the lever's ceiling); (ii) at least some stalls are not the mapping call at all. Also MEASURED: in all stall headlines the views' lock is held by 0 — the mapping call precedes the stall (17:17:19-20Z: 457 ms hold and 453 ms wait, frames 13 → 17 → 13 → 4 → 0), it is not inside it. Cause is upstream of the stall, unproven.

## 6. The cheapest count to settle the prize (no build, no probe)

The exe already prints, once a second to `VICTORY_DSTORAGE_LOG=<file>` (not to `victory.log`, so no launcher log filter can miss it), the `M` line from `map_costs` (CODE 1642): the 15 counters in order — **title calls, pages, ms total, ms longest, ms lock-wait, copy calls, copy ms, unmap calls, unmap ms, split calls, split ms, map calls, map ms, commit calls, commit ms** (MAX-FREEZE-LOCK-1 §0.2 read the same columns).

That one run answers the only question that decides (a) and prices (c3): **where does the 147-457 ms go — unmap, split, map or commit, and how much of it is ours (copies) vs the title's?** Bars, fixed before the run:
- unmap+split ≥ 50 % of the worst seconds' syscall ms → (a) has a half-prize on paper; design it with the flush set of §4a and re-refute.
- map ≥ 50 % → persistence is dead by construction (memorised here, no build).
- commit ≥ 50 % → the lever is pre-commit (`lean`/`SECTION_WINDOW`), not views at all; and it would explain a 457 ms call under commit pressure.
- copies (ours) ≥ 50 % → the lever is (c4)/coalescing, not the title's lifetime choices.
Positive control that must read near zero: a menu second with no streaming (title calls ≈ 0, ms ≈ 0). Must-fail control for the M line itself: a run at `VICTORY_PAGE_MAP_COALESCE=0` (per-page) must raise the unmap/map counts for the same work — if it does not, the columns are mis-ordered.

If the M split is ambiguous, one count-only build (~15 lines, off by default): at every take whose hold exceeds 50 ms, record (a) the call path and syscall split already in `Call`, (b) the *views in the target section* (count of `Physical.views` entries with the same section handle — cheap with a per-section counter maintained on insert/remove), (c) the section's pages. The decisive correlation: hold vs views-in-section across many slow calls at a fixed section size. Also note: the one existing view census ("census, the title's views of physical pages: N of M MB; P of them one 64 KiB page", inplace.rs 1287-1293) is gated behind `VICTORY_INPLACE_PROBE` (inplace.rs 60-62, 1400+), which also **runs a real card probe** — so it is not a count-only read and should not be turned on for a measured run without saying so.

## 7. Recommendation

1. **Do not build (b).** Contract death (§3.1/§3.2), host direction wrong, no prize over (a).
2. **Do not build (c) as "no-walk".** Kernel; no user-mode handle. Keep (c4) as a named future lane.
3. **Run the M-line count first** (freeze-fix exe as staged, `VICTORY_DSTORAGE_LOG` set, `SECTION_MB=2`, 32 lists, 10 min in-world, GAME-LOCK): one run, no build, decides (a) vs (c3) vs "commit" vs "our copies".
4. **In parallel on paper, (c2)** — per-section sharding of `PHYSICAL` — is the only change that attacks the *wait*, which section size leaves at ~0.7 s. Design with the must-fail control in §4c2; it is small and contract-free.
5. Only if the M line says unmap+split dominates **and** a counter shows a meaningful share of unmaps never followed by a map, design (a) *as the deferred-drain variant only*, with the flush set (map/free/VirtualFree/shutdown) and the three must-fail tests. Its title-visible SILENT window (stale read instead of a fault) needs the user's sign-off before it is ever live.

## 8. What is unproven (do not present as settled)

- **The mechanism.** "Windows walks a big section's view list" is a GUESS: Exa found no source, ReactOS's open MM has no such list, and the dose-response fits three mechanisms equally (per-section kernel lock, PTE-page count, commit work). The M line splits the syscall but not the cause.
- **That the mapping call causes the 2 s stalls.** MEASURED: a 457 ms hold and 453 ms wait precede one stall by 1-2 s; a 2 s stall also occurred at `SECTION_MB=2` with holds ≤ 3.5 ms. The view-lock holders are empty at every stall headline. Causal chain unproven.
- **What the sibling `VICTORY_XMEM_PERSISTENT_VIEW` does** (FX PR #231/#872): name only, code not readable; GUESS that it is this idea.
- **The commit-charge and section-lifetime numbers** for kept views (GUESS, unmeasured).
- **Whether a title ever unmaps without remapping** (the only case (a) helps). Not counted; the `M` line's unmap-minus-map count per second is the cheapest proxy and is in the same run.