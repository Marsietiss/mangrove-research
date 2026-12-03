# SUBSTRATE-REVIEW-1: independent review of the LOW_PRIVATE_WATCH zero-copy substrate port (2026-12-02)

Review sub-agent (NOT the author). Read-only: no code edit, no build, no game run, no subagent.
Target: worktree `W\build-substrate-wire`, branch `max/substrate-wire`, head **49e861801**, base
**4030004c9** (= max/fox-all). Diff `4030004c9..49e861801`: 12 files, 1751 ins / 17 del. Commits
7491c1b92 (GPU asking + L0 connection), fc5643c75 (HLE xmem private + hooks), 49e861801 (any_view deref).
**titlewins EXCLUDED: verified 0 refs** to titlewins/title_wins/landing_yield/keep_title/put_us in the diff (CODE).

Compile/test status: the brief says check.py NO NEW FAILURES (shadow 91/0, inplace 10/0, lock 145/0,
smoke 333/0). NOTE a discrepancy: `SUBSTRATE-WIRE-1.md` s0/s8 still says BUILD/TEST PENDING (no cargo,
MEASURE lock + RAM floor at the time it was written). The brief is newer; I take its word that MAX ran
check.py after the note. **I did not build or run anything myself** — this review is logic/contract/races/must-fail.

## VERDICT: RUN WITH CHANGES

One definite logic gap in the asking substrate (P1-A) should be fixed before the run (a ~6-line change)
or at least given a must-fail test and a refusal counter; it is silent data loss if the title's layout
reaches it. The rest are run conditions (measurement bar, picture gate) and P2 hardening. The substrate
is switch-gated, default off = byte-identical (verified by CODE + `off_keeps_the_old_views`), and the
alias/fallback/declared-landing/heap-lifetime mechanisms hold up under attack. The run is a MEASUREMENT
of an UNKNOWN net (the substrate alone was a judged loss), not a presumed win.

---

## P1 findings (concrete sequence + smallest fix)

### P1-A (CODE, logic gap — fix before run): `by_allocation` skips non-view memory OUTSIDE the reservation, and a partial answer is taken as complete

`watch/lowprivate.rs:91 by_allocation` splits `[start,end)` by the run table `RUNS`. Every part not in
`RUNS` is treated as a "hole": `if any_view(at,to) { refused } else { continue }` (lines 119-127) — i.e.
a hole that holds no view is assumed to hold **nothing** and is skipped. That assumption is only valid
**inside** the noted reservation, where holes are placeholders. But `kernel_written` (watch.rs:680)
routes to `by_allocation` whenever `touches(first*PAGE,last*PAGE)` — the range merely **overlaps** a
reservation; it may extend **outside** it. The outside part is not in `RUNS` → hole → if it is private
non-view memory (`any_view` false) it is **skipped**, and `by_allocation` returns `Some(pages)` naming
only the inside runs' pages.

The caller treats that partial answer as the complete written set:
- `ask_run` (watch.rs:1543): `if !known_view && let Some(pages) = kernel_written(first,last) { written.extend(pages); asked.push((first,last)); return; }` — the whole range is marked asked.
- `writes_with` (watch.rs:1622): `Some(pages) => pages` → `note_found(&pages, first, last)`.

So title writes in the outside part since the last asking are **not named → not sent → stale bytes on
the card** (silent picture corruption). Before the port, `kernel_written_in` on the whole joined range
would call `GetWriteWatch` across the private run + the outside memory, the kernel refuses across
allocations / non-watched memory → `None` → safe guard/whole-copy fallback. The port turns that safe
`None` into a lossy partial `Some`.

**Concrete breaking sequence (CODE; reachability GUESS, layout-dependent):**
1. Reservation noted at `[R, R+185MB)`. A private run ends at `R+185MB`.
2. The title has a private non-view allocation just past the reservation (low-4GB `XMemAlloc` 32-bit:
   descriptor/pipeline/command memory is `MEM_PRIVATE`, `any_view` false), within 1 MiB of the boundary.
3. A submission reads a buffer at the reservation tail and that outside buffer. `ask_ahead`/`ask_more`
   join them: `ahead_gap(gap, last, next)` (watch.rs:991) returns `GAP` (1 MiB) because
   `touches(last*PAGE, next*PAGE)` is true for the **straddling** gap. The joined asking range spans
   inside + outside.
4. `by_allocation`: inside part asked; outside part = hole, `any_view` false → skipped → `Some` partial.
5. `ask_run` marks the whole range asked with the outside writes missing → refresh sends only the inside
   pages → the outside buffer's title writes are lost every frame the join repeats.

The same gap exists for any **committed non-run hole inside** the reservation (e.g. a direct
`XMemVirtualAlloc` commit the substrate does not note) — skipped instead of refused. The design assumes
holes inside are placeholders (reasonable for this title: census shows only mapping calls), but the
outside case is a definite logic error regardless of layout.

**Smallest fix:** in `by_allocation`'s hole branch, only skip a hole that lies **wholly inside a noted
reservation**; otherwise ask it normally and refuse on `None`:
```
if !run {
    if crate::inplace::any_view(at, to) { refused = true; break; }
    if !inside_a_noted_reservation(at, to) {           // RANGES containment, not RUNS
        match ask(at, to) { Some(p) => merge(p), None => { refused = true; break; } }
    }
    continue;
}
```
(A straddling hole part asked whole → `GetWriteWatch` refuses over the placeholder → `None` → safe.)
Add a must-fail test: a layout with a private write-watched (and a private non-watched) allocation just
outside the reservation, a joined asking across the boundary, a title write outside → it must be named
(or the whole refused), never silently dropped. **The ported test
`an_asking_across_the_private_runs_is_made_by_allocation` does NOT cover this**: its asking range is the
whole 8-page layout, entirely inside the reservation; it would pass with the bug present (attack #7).
`inside_the_runs_askings_join_only_small_gaps` tests "beyond the reservation" with both endpoints
outside, never a straddling gap.

### P1-B (MEASURED, run condition): the asking-cost net is UNKNOWN; the substrate alone was a judged loss

Run 142909 measured **3.74 ms/frame of askings over 3428 MB walked** against ~2 ms of guard waits it
replaces; a second rig (tikD1337) saw no frame gain (WORKBOARD 14:29 / 1564; PROJECT.md "Judged, do not
re-run"). The third-exe optimizations (no VirtualQuery, run table, <=1 MiB joins) are preserved here but
their judge run was **never done**. With L0_DMA saving the CPU copy+upload the net is UNKNOWN. This run
must be read as a measurement, not a win. **Exact frame-line fields (CODE):**
- lowprivate line (`watch::low_private_line`, after the guards' line): `... N askings made run by run
  (A runs asked, R refused ...), X ms in them, Y MB walked; P 4 KiB pages named written: S landed by us
  ..., T the title's`. **X ms** = asking cost, **Y MB** walked, **R** must be 0 (a refused asking =
  whole-copy feedback; the first exe's 3.1 GB/frame must NOT return).
- L0_DMA line (`shadow::L0_DMA_STATS` / `L0_OPENED`): **MB/runs** sent straight + **buffers opened**.
  Default route 0/0; with the substrate >0 for copies that fit one run.
- Also `copies` ms, guards' lock waits, protection changes (expect down), `VICTORY_SEND_OWN` MB / card pieces.
**Bar:** net = (guard waits + copies + CPU upload saved by L0) down MORE than (X ms asking) up, at
MATCHED DRAWS, picture unchanged. X well under ~2 ms needs Y well under ~400 MB/frame; if submissions
read the whole 174 MB heap copy each time, Y ~3.4 GB → ~16 ms at the busy rate → cannot beat the guards.
Do not promote on the substrate alone.

### P1-C (KIT/CODE, carried from FOX-ALL-REVIEW-1 / FOX-ZEROCOPY-1): CP-A25 L0 read-at-execution weakness

L0_DMA's `CopyBufferRegion` reads title memory when the submission **runs**, not at prepare. A title
store after the submit call reaches that submission (weaker than SEND_OWN's snapshot). CP-A25
(`docs/contracts/CP.md:44`) makes that the title's race with no promised outcome; the layer's exposure is
real under relay. Off by default; **no device-free must-fail exists**. Condition: HARD PICTURE GATE on
the all-on arm (recorder KEEP, user eye; a glitch the OFF arm lacks ends the arm); no default-on without
a per-flight ring or a refresh wait on the last flight that read the heap.

### P1-D (CODE, test gap): the heap-lifetime fix has no must-fail

`shadow::l0_dma_let_go` (shadow.rs:1131) + `L0Dma{slot:Mutex<Option<L0Slot>>, gone:AtomicBool}` is argued
by CODE only (SUBSTRATE-WIRE-1 s3b/s8 admits no dedicated test). I verified the TOCTOU is closed on x86
(see "could not break"), but a two-thread must-fail (a flight reading the heap vs a fallback letting it
go, asserting no free under an unfinished flight) is owed before default-on. For this switch-gated run
(0 fallbacks observed in run 135943) it is acceptable with the picture gate.

---

## P2 findings (hardening; safe-direction failures)

- **P2-A (CODE):** `l0_dma_let_go` scans `map.range(..(end,0)).rev().take(256)` (shadow.rs:1148). If >256
  shadows overlap the changing run, some heaps are not marked gone → not dropped → `back()`'s
  VirtualProtect/VirtualFree fails (error 87) → run stays private (counted, error logged). Safe direction
  (no free under a flight) but the fallback fails. Unlikely for one run; raise/remove the cap or walk all
  overlapping entries.
- **P2-B (CODE):** `back()` failure path (xmem/lowprivate.rs:300-323): `title_memory_unmapping(at,len)`
  was already told (line 278) and is NOT undone when VirtualFree fails and the run is restored private
  (RUNS re-inserted, PAGES_AT/shown restored). The watch/shadow state for the range was invalidated
  (remap_invalidate, PUBLISHED/PROTECTED cleared) while the range is still private and in RUNS. The next
  asking re-names it (GetWriteWatch succeeds) and `title_memory_remapped` is not re-told, so the shadow
  may treat it inconsistently until the next remap. Rare (only on error 87 after let_go, which the P2-4
  fix should prevent). Smallest fix: on the failure path re-tell `title_memory_remapped(at,len)` (or skip
  the unmapping notice until the release succeeds).
- **P2-C (CODE):** `scatter` uses `ok &= lowprivate::clear(...)` (xmem.rs:1940) and continues on failure,
  unlike `map_alias`/`map_aliases` which `return false` early. A failed clear leaves a run private while
  scatter maps views over it → per-page host failure (ok=false), not a loss, but inconsistent. Make it an
  early return like the alias paths.
- **P2-D (CODE):** `L0Slot{heap, buffer}` drops heap before buffer (field order). A placed resource should
  outlive its heap. Benign here: the heap was opened over the title's pages (does not own them) and the
  flight wait guarantees no GPU work references it at drop. Still, drop buffer before heap for hygiene.
- **P2-E (CODE, noted gap):** `XMemVirtualQuery` still reports MEM_MAPPED for private runs (its only
  caller, the BVH builder, reads flags/state). Carried from the old substrate; not changed here. MEM-A33
  is SILENT on query fields, so legal, but count/verify the BVH builder is unaffected.

---

## What I tried and could NOT break (CODE reasoning, kit 10.0.26100.9661)

1. **Alias fallback / one memory per page (MEM-A16, MEM-A14; old AL-1/AL-3).** `make` holds PHYSICAL
   (`&mut Physical`) + `_changing` (xmem.rs:1601 hook is after the `_changing` at ~1597); every other
   mapper (`XMemMapPhysicalPages`, `map_alias`, `map_aliases`, `scatter`) takes PHYSICAL. So no page can
   be shown elsewhere between the SHOWN check (lowprivate.rs:374) and the private replace — the check and
   the replace are under the same lock all mappers take. `clear`/`clear_for_aliases` fall back runs that
   are a page-mapping-copy source, an alias target, or partially remapped, BEFORE the mapping change.
   Tests `an_alias_of_a_private_page_falls_back_to_views`, `pages_shown_elsewhere_stay_views`,
   `page_mapping_copies_and_scatters_fall_back_too` are genuine must-fail (assert kind==MEM_MAPPED + bytes
   seen at both addresses; a broken fallback leaves MEM_PRIVATE / diverges → fail).
2. **Lost title write between read-only protect and view re-application (WT-A1).** `back()` protects
   PAGE_READONLY (line 283) BEFORE copy-out (284-290); a title write during copy-out faults and
   `came_back` re-applies it on the view after `_changing` ends. Bytes written in the window between
   RUNS.remove (277) and protect (283) are still copied out (full copy, not incremental). After fallback,
   `title_memory_unmapping` + the view mapping's `title_memory_remapped` call `remap_invalidate` + `open`
   (watch.rs:6702/6717) → the shadow's copies over the range are invalidated → next refresh re-copies
   whole from the view. So a missed asking during the fallback window does not leave stale bytes.
   `a_title_thread_goes_on_using_the_rest_of_a_private_run` (30 rounds, concurrent counter) is the must-fail.
3. **DirectStorage GATE deadlock.** `make` takes `GATE.try_write` (never blocks; 50 ms cap then stays
   views, counted BUSY). `write_physical`/`page_window` hold GATE shared; `into_pages` drops the window
   before `pages_written` (dstorage.rs:2415) so the notice cannot wait on a mapping change that needs
   GATE exclusive while the window holds shared. `write()` holds PAGES_AT.read for the copy; `back()`
   takes PAGES_AT.write to remove entries → waits for in-progress writes; PHYSICAL excludes make/back
   from write_physical anyway. No cycle found.
4. **L0 heap-lifetime TOCTOU (attack #4).** `STARTED.fetch_add` (host.rs:11692) happens at the START of
   preparing, BEFORE `ask_once` and BEFORE the layout that calls `card_l0_dma_allows`. `l0_dma_let_go`
   marks `gone` FIRST, then reads `STARTED`. Classic store-buffer litmus: let_go = store gone, load
   STARTED; submission = locked RMW STARTED (fetch_add), load gone. The locked RMW is a full fence on
   x86, so either let_go's STARTED.load includes the submission (→ target covers it → wait) or the
   submission's gone.load sees true (→ allows=false → no heap use). `card_l0_dma` still returns the buffer
   clone while slot is Some, so a submission already laid out records its runs (no TOCTOU). The wait
   `landed_ticket() >= STARTED + queued` (FINISHED - bury_lag, lag 64/16) covers every begun/queued
   submission past the bury lag. `back()` calls let_go holding ONLY PHYSICAL; the GPU side (host.rs,
   land.rs) never takes xmem PHYSICAL (grep: 0 hits), and FINISHED advances on the fence path without it
   → no deadlock while waiting. Timeout (5 s) → `host::retire` (dropped after flights) + release fails →
   run stays private; never a free under a flight. **Could not break it on x86.** (Relaxed gone ordering
   is acceptable only because of the locked fetch_add; on a weak-memory arch it would need acquire/release
   — not a target here.)
5. **Declared landings (attack #5; card DMA names 0 pages, MEASURED s4b).** `note_landing` (shadow.rs:7943)
   is called by the land path whenever `merged > 0`, class-agnostic (private included). `land_echo()`
   defaults ON (`toggled!` = unset != "0", switch.rs:24). The refresh `take_now` → `take_landed` →
   `take_landed_in` (shadow.rs:7137/7244) compares title memory vs the CPU side per 4 KiB and sends only
   what differs; even without land_echo the normal `word_runs` compare sends only changed bytes. The
   landing writes BOTH title memory and the CPU side (`land::piece`), so a landing-alone page matches and
   is not sent; a title store beside it differs and is sent. `count` (watch/lowprivate.rs:160) splits
   ours/title for the line only — **nothing named is dropped**. Must-fail
   `in_write_watched_memory_a_landing_is_named_but_only_the_title_s_bytes_go_up` asserts joined(dirty) ==
   [page2, page5]; a dropped compare would send pages 1/3 too → fail.
6. **Default-off byte identity (attack #6).** `on()` reads env once; off → `reserved()` notes nothing →
   RANGES empty, ANY false. Then: `touches` false → `kernel_written_in` normal; `ahead_gap` returns gap
   unchanged; `gate()` None → write_physical/page_window old path; `physical.private` empty → clear/same/
   make skipped; `inside()` false; `refuses_free`/`released` gated on `any()` false; `low_private_line`
   None; `l0_dma_let_go` only reachable from `back()` (never off); L0 never opens (`private_whole` refuses
   guarded/view memory). `off_keeps_the_old_views` asserts MEM_MAPPED + !inside. Byte-identical (CODE).
7. **174 MB multi-run copy stays refused; refused L0 falls back to CPU (attack #3).** `private_whole`
   (inplace.rs:732) = VirtualQuery one region MEM_PRIVATE|MEM_COMMIT|PAGE_READWRITE covering the range;
   the 174 MB copy spans 3 runs + a 2 MB hole → first region too short → false → no heap → CPU side up as
   before. `card_l0_dma_allows` = `l0_run_allowed(!gone, !allow_uav, !changes_only, !send_changed,
   !written, bounds)`; a refused run goes to `copy.runs` (upload). Must-fail
   `l0_runs_take_no_upload_room_and_refused_runs_do_not` (host/send) + `l0_dma_refuses_anything_a_shader_writes`.
8. **Asking split / join correctness inside the reservation.** `by_allocation` run/hole split is correct
   for inside-reservation placeholders; the 64 KiB-page merge across runs is defensive (runs are 64 KiB
   aligned, no page is cut). `kernel_written_in` count = (end-start)/KERNEL_PAGE, byte addresses, correct.
   The run table is told after make / before let-go; a stale entry asking freed memory → GetWriteWatch
   refuses → None → safe (counted R). The gap is P1-A (outside parts), not the inside split.

## What was NOT checked

- **No build, no check.py, no test run, no card test by me** (brief). The compile/test status is taken
  from the brief; `SUBSTRATE-WIRE-1.md` still says PENDING (discrepancy noted above). The must-fail tests
  are ported but I did not execute them; I assessed whether they CAN fail by reading.
- **P1-A reachability**: whether the title actually places private non-view memory within 1 MiB of the
  reservation boundary that a submission reads together with reservation memory. The logic gap is
  definite; the layout hit is GUESS. A count run (R refused, plus a counter for outside-reservation hole
  parts) would answer it cheaply.
- The full `shadow::`/relay integration of land_echo + L0 under VICTORY_RELAY at 256 lists (only the
  unit-level declared-landings test read).
- The asking-cost net (P1-B) — only the A/B decides.
- `XMemVirtualQuery` MEM_MAPPED effect on the BVH builder (P2-E) — not traced.
- Card-level `card_low_private_memory_opens_in_place_and_stays_watched` (ignored) — not run; the s4b
  result (0 missed, GPU write names 0 pages) is taken from MAX-LOWPRIVATE-1 (MEASURED on the 5080).

## Contract map (current ids in docs/contracts; old AL-1/AL-3/MEM-7 mapped)

| rule (current id) | what the port does | status | control |
|---|---|---|---|
| MEM-A16 (one memory per page at every address; old AL-1/AL-3) | private only where no page shown elsewhere; bytes in/out on every map/unmap/remap; alias/scatter/page-copy/partial-remap → views first | KEPT (CODE) | an_alias_of_a_private_page_falls_back_to_views; page_mapping_copies_and_scatters_fall_back_too; bytes_go_in_and_out_with_the_pages |
| MEM-A14 (map over replaces; null unmaps) | clear before the change; same mapping again a no-op | KEPT (CODE) | bytes_go_in_and_out_with_the_pages |
| MEM-A5 (placeholder split/replace exact) | reservation stays placeholder; per-mapping MEM_REPLACE_PLACEHOLDER | KEPT (CODE) | off_keeps_the_old_views; low_private_part |
| MEM-A8 (cache fixed at reserve) | host write-back unchanged | KEPT (CODE) | — |
| MEM-A6 (commits not zeroed) | bytes copied IN from the pages (stricter than contract) | KEPT (CODE) | bytes_go_in_and_out_with_the_pages |
| WT-A7 (kernel page-granular write watch; old MEM-7) | private runs write-watched; asked run by run; nothing named dropped | KEPT inside reservation; **P1-A outside** | every_cpu_write_in_a_private_run_is_reported; an_asking_across_the_private_runs_is_made_by_allocation (does NOT cover outside) |
| WT-A1 (title store never waits/faults) | run read-write; fallback's read-only moment → came_back re-applies on the view | KEPT (CODE) | a_title_thread_goes_on_using_the_rest_of_a_private_run |
| LD-A1 (one copy; GPU store in place) | L0 only !allow_uav; heap is the title's memory | KEPT (CODE) | l0_dma_refuses_anything_a_shader_writes |
| CP-A25 (reads at execution; title's post-submit race) | L0 reads title memory when the submission runs | UNPROVEN (P1-C, picture gate) | no device-free must-fail; A/B picture check |
| MEM-A26/LD-A11 (CPU reads of WC see GPU bytes) | title reads its own private memory; landings declared | KEPT for private (CODE) | in_write_watched_memory_a_landing_is_named_but_only_the_title_s_bytes_go_up |
| MEM-A33 (query fields SILENT) | XMemVirtualQuery still MEM_MAPPED for private runs | SILENT, counted gap (P2-E) | — |
| our rule: default off = byte-identical | every branch behind empty-map/false-atomic | KEPT (CODE) | off_keeps_the_old_views |
| our rule: a must-fail per claim | 7 xmem + 3 watch + 2 inplace + 1 shadow | mostly KEPT; **P1-A and P1-D lack one** | named above |

SILENT rules are not licence: the asking cost (kit silent on host backing) is counted/measured (P1-B);
CP-A25's read moment is the known L0 weakness, picture-gated.

## Sources used

graphify-notes query (LOW_PRIVATE_WATCH/substrate: confirmed the parked verdict, run 142909 3.74 ms/3428 MB).
graphify-code query (watch.rs kernel_written/ask_run/writes_with/ask_ahead; snapshot src-current 11-30,
stale for fox-all — every cited line re-read in the worktree). graphify-kit available; kit facts from
MAX-LOWPRIVATE-1 s1 (kit 10.0.26100.9661) + docs/contracts MEM/WT/CP/LD (current ids). `W\docs\anchors\
LOCK_ORDER.md` (primitives; proven order in contracts). WORKBOARD tail + MAX-LOWPRIVATE-1 / SUBSTRATE-WIRE-1
/ FOX-ZEROCOPY-1 / FOX-ALL-REVIEW-1 read. **Exa: not used** — no driver/D3D12 question arose that the kit
facts + the code's own SAFETY/header comments + the x86 memory-model reasoning did not answer (error 87
under an open heap, OpenExistingHeapFromAddress1, CopyBufferRegion execution-time read, locked-RMW
ordering). Labels: KIT / CODE / MEASURED / GUESS per claim.