# ALLOC-VERSION-WAIT-DESIGN-1: per-allocation versioning and wait scoping (design on paper)

Status: REVISION 2 (post-refute). Independent refute NEXT-VERSION-REFUTE-1 (ae2d20ee) returned
BUILD THE COUNT ONLY, no P0. Every P1/P2/X-item is answered in the text below (sec 14 "Answers
to the refute"), each with a named failing test and a must-pass counterpart. The withdrawn
overclaims are marked WITHDRAWN at the point they were made and listed in sec 14. The co-owned
record (AllocRecord v1, four fields, per-backing key) is stated IDENTICALLY in this design and
in LATE-UPLOAD-RACE-DESIGN-1.md so the two cannot drift. Nothing built or run. Documents only.
Count stage C0 is BUILDABLE now (its findings are answered); the V1/W1 fix arms remain blocked
on the count being read, a re-refute of this changed design, and independent review (sec 14).
Baseline read: `build-l5-pb14` at **8c2ad1e** (one commit past the L5 audit's 9207eb3; the
PB-14 span gate is extracted into `l0_span.rs`). Every `crates/...` line below was re-read
in that worktree; the code graph snapshot (`src-current`, c651a290e) is a different commit
and was used for orientation only.
Kit: GDKX 10.0.26100.9661 via `docs/contracts/` (MEM, WT, CP, GX, LD, zero-copy PB-1..22).
No kit text reproduced; rule ids are our own contract ids.

Sources used (holy-grail rule): graphify-notes (topic query: settle / generation / remap /
PB-4 / PB-12 / PB-13 / PB-18; located SETTLE-WAIT-DESIGN-1, L5-CORRESPONDENCE-1,
L5-REFINEMENT-1, RING-PUTBACK-1, the board settle lines). graphify-code (orientation on
wait_for_other_writers / relay_wait / writers_landed / lookup_with / placed_for; every cite
re-read in 8c2ad1e). graphify-kit: not re-opened (the rows that decide correctness are
already in docs/contracts from that kit; the wait and the placed-resource bookkeeping are
host-side, on which the kit is SILENT). Exa: not used (no web fact decides a host shadow
wait or a backing-generation stamp; the one D3D12 point, queue Wait on a CPU-signalled
fence, is parked and marked GUESS). Prior MEASURED results cited to their notes, not re-run.

Two orders, one shared record:
1. VERSION the backing allocations so a remap cannot leave stale placed resources alive.
2. TRACK the last GPU writer and its fence PER ALLOCATION instead of settling the whole frame.

They share a per-allocation record. Their obligations are kept separate below.

Evidence labels: KIT (console guarantee, via contracts), MEASURED (a prior run/canary,
cited), CODE (inspection at 8c2ad1e), GUESS (inference, not measured). Limits: H_Lim /
I_Lim / U_Lim per the HARD rule. PB-13 stays the only H_Lim.

---

## 0. Contract map (rule id -> what the design does -> verdict + its test)

| Rule | What the design does | Verdict | Test (must-fail named) |
|---|---|---|---|
| PB-1 backing identity = (section, gen, 64KiB offset) | adds the explicit `gen` the identity lacks today | KEPT (target) | `contract_pb01_two_vas_one_home`: two VAs over one page resolve to one (section,gen,off); must fail if gen is dropped from the key |
| PB-4 generation changes on destroy/recreate/unmap/remap/page replacement; stale lookups invalidated; handle reuse never turns an old home into a new backing | increments gen on every remap path (sec 2), stamps every placed resource, refuses/rebuilds a stale use at the consumer (sec 3) | KEPT by design; today PARTIAL/UNKNOWN (CODE, L5-CORRESPONDENCE-1 P3) | `contract_pb04_remap_invalidates_stale_placed`: place, remap, use -> refused; must fail with the gen check removed |
| PB-7 home alive until last referencing flight retires; GPU fence and CPU landing separate edges | the writer record carries both edges; retirement unchanged (queue order) | KEPT | `contract_pb07_two_edges`: a waiter on the GPU fence does not proceed before the CPU landing it needs; must fail if the edges are conflated |
| PB-8 fence authority = queue order + ordered retirement, NOT a per-backing numeric fence; pre-remap borrower keeps its backing, new lookup sees the new one | the per-allocation fence is for WAIT SCOPING only, never retirement authority; an in-flight borrower keeps the old backing to its fence, a new lookup sees the new gen | KEPT (careful) | `contract_pb08_borrower_keeps_backing`: a flight laid out before remap still records its runs; must fail if gen invalidation retires an in-flight borrower early |
| PB-10 going-back lease; prepare must not remove a mid-back run's read-only guard | untouched (no guard change) | KEPT | existing lowprivate lease tests |
| PB-12 a write to a held page loses no bytes | scoped wait still ensures A's landing completed before A's refresh reads A; merge unchanged | KEPT | `contract_pb12_no_lost_write_scoped`: a title store after submit survives the scoped landing; must fail if the wait skips A's own writer |
| PB-13 GPU DMA writes bypass the CPU dirty bit; landings DECLARED | the writer record is populated from DECLARED writes (`gpu_writes` shadow.rs:6314 -> `defer_gpu_write` host.rs:13677 -> `Step::GpuWrite` -> `declared_writes` host.rs:8857 -> `flight.back`), never from the watch. CORRECTED (A-P1-2): `Shadow::writing` (6581) is the refresh-side book, NOT the wait's source, and BOTH books early-return for placed copies (6320/6582), so a NEW placed-copy declaration path is required (sec 5.2b) | KEPT for non-placed card-home writers (this is the mechanism PB-13 forces); placed-copy coverage is a NEW path, not existing | `contract_pb13_dma_writer_declared`: a GPU write with watch bit 0 is still in the writer record; must fail if the record reads the watch. `contract_pb13_placed_copy_writer_declared` (T12): a placed copy's in-air GPU write to a backing aliases another copy's refresh; must fail today (gpu_writes returns early at 6320, the refresh is ungated) |
| PB-18 source epoch / completion ordering | scoping changes WHEN a refresh reads, not epoch admission; no live L0 read admitted | KEPT (ordering invariant); PB-18's open core is separate | `contract_pb18_scoped_refresh_not_before_done`: a scoped refresh never reads a source after the title was told done and reused it; must fail on the premature-read rung |
| CP-A25 a submission reads every title write before its submit call | re-ask after any plan change preserved (HACKS1 P0-1) | KEPT | `contract_cp_25_write_before_submit` on the scoped path |
| CP-A14 every host copy our artefact; store only what the card changed | landing merge unchanged | KEPT | existing safecopy merge tests |
| CP-A2 SILENT read moment | scoping keeps the read at submit or after the needed writer's landing; nothing new leans on reading later | SILENT, counted | n/a (no new freedom used) |
| LD-A1 one copy; bytes the GPU never stores keep the CPU value | the refresh after the scoped wait reads title memory = the landed value | KEPT | `contract_ld_01_scoped_refresh_byte_exact` |
| LD-A15 SILENT title CPU and GPU store the same byte in flight | not served, counted | SILENT | existing overlap count |
| MEM-A14 remap replaces the old mapping; NULL unmaps; reservation stays | gen increments on replacement and on NULL unmap | KEPT | `contract_mem14_remap_bumps_gen` |
| MEM-A16 all addresses show the same bytes | aliases share one backing identity + gen | KEPT | `contract_mem16_alias_one_gen` |
| MEM-A21 SILENT views still mapped when pages freed | counted; fail-closed to copy | SILENT | count of freed-while-mapped |
| GX-A10 fence before reuse | the per-allocation writer fence is the reuse authority for the scoped wait | KEPT | `contract_gx10_fence_before_scoped_reuse` |
| GX-A31 SILENT raw memory free/remap under GPU work; frame events license reuse | gen invalidation is stricter than the kit (kit silent); counted | SILENT | count of remaps under flights |
| WT-A14 SILENT concurrent access during a mapping change | the bounded remap guard (title_memory_remapping_in) unchanged | SILENT | existing came_back tests |

Our rule "a placed resource is refused when its recorded generation is stale" is STRICTER
than the contract: the kit only needs the title to see the right bytes after it is told
(LD-A2/A3). We keep the stricter rule because it is what stops a stale placed resource from
reading a backing that no longer exists. SILENT rows are counted, never served; changing
title-visible behaviour there needs the user's sign-off.

---

## 1. What exists today (CODE, 8c2ad1e), and the two gaps

### 1.1 Backing identity has no explicit generation
- HLE: `Slice { section: Arc<Section>, index: usize }` (xmem.rs:793-796). `Physical.views:
  BTreeMap<usize,(usize,Slice)>` (:801), `slice_at` (:812-821) returns the CURRENT Slice for
  an address. `Pages.pages: HashMap<usize,Slice>` (:827) maps a page NUMBER to its Slice.
  No `gen` field anywhere (confirms L5-CORRESPONDENCE-1 P3: PARTIAL/UNKNOWN).
- `VICTORY_PAGE_RECYCLE` (xmem.rs:836, default 0): off, page numbers only grow
  (`take_with` :849-853); at the 21-bit `PAGE_LIMIT` (:834) freed runs are reissued
  (:862-868). Handle reuse: `Section::drop` (:771-788) calls `title_memory_section_gone`
  (:784) then `CloseHandle` (:786); Windows may reissue the HANDLE value.
- GPU-side registries are keyed by ADDRESS, not by (section,gen,offset):
  - `inplace::Views` (inplace.rs:366-381): `views` by address -> (len, section HANDLE,
    offset); `pages` by (handle,offset) -> addresses; `sections` Vec<(handle,bytes,committed)>.
    Handle reuse handled at creation: `title_memory_section` (:410-417) retains old entries
    by handle ("A handle's number given out again", :413-415).
  - `placeonion` BOOK by reservation address; `Slot::Open(Placement{buffer,heap,gpu,at,bytes})`
    (placeonion.rs:180, placed_for :386-409, freeing :451-473).
  - `placegarlic` similar (placegarlic.rs:220/241/407/427).
  - `shadow::buffers()` / `LOOSE` by (start,len); `Entry{shadow:Option<Arc<Shadow>>}`.
- A placed resource records NO backing generation:
  - `Shadow.place = InPlace { heap: Option<ID3D12Heap>, bias }` (shadow.rs:199-202, 290).
  - `Shadow.id: u64` (:261-263) is unique per COPY object ("one let go and another made may
    share its address"), a generation-like guarantee at the copy level, NOT tied to the
    backing allocation's generation.
  - `L0Dma { slot, gone: AtomicBool, bias, off, span_len, allow_uav, stable }`
    (shadow.rs:1124-1158): `gone` is a bool, not a generation.
- Existing generation-like mechanisms (precedents, none is a backing generation):
  - `memclass::GENERATION` (memclass.rs:122), bumped on protection/freed/cover (:176,:216,:229),
    read by `Shadow.ucls` class cache (shadow.rs:300-303, unified_classes :6541-6557). NOT
    bumped on a pure remap (remap calls `allocclass::forget_within`/`note`, and allocclass has
    no generation: allocclass.rs:189/203/270/291/298).
  - `watch::REMAP_EPOCH` (watch.rs:7093), a GLOBAL counter bumped on every remap/unmap/free
    (remap_invalidate :7100-7106), read by `remap_epoch` (:7095) for the cross-submission
    readable-span cache (card_steps::invalidate_mapped_range :7103). Not per-allocation, not
    stamped on placed resources.
  - descriptor view generation: the title's heap handle is `[tag, index, generation]`
    (descriptor/host.rs:704-705); each slot records `(index, generation)` in `made`
    (:278-279); `remapped(at,len)` (:1148-1172) records ranges a deferred pass takes to mark
    slots stale. This is a DESCRIPTOR VIEW generation, not a backing generation, but it is
    the precedent for a generation-stamped handle the design follows.
  - `ringbook` per-chunk `epoch` (ringbook.rs:138/200/307), observer only (Off/Check/Live),
    counts `epoch_violations` (:106/316/361), prevents nothing.

### 1.2 Invalidation today is address/range-based, immediate for registries, deferred for cached holders
- Remap (`XMemMapPhysicalPages`, xmem.rs:1586): `unmap` (:1637) -> `title_memory_unmapping`
  (watch.rs:7133) -> `remap_invalidate` (REMAP_EPOCH++), `views_forget`, `texback::remapped`,
  `resource::unmapped` (record only; sweep OFF by default, resource.rs:2237/2255),
  `lazy::freed`, guard clear; then `title_memory_changed` (:7147). `map` (:2398) ->
  `title_memory_remapped` (:2408) -> `remap_invalidate`, `views_forget`, `texback::remapped`,
  `resource::remapped`, `open(title_memory_changed)` (:7125).
- `title_memory_changed` (watch.rs:7403) -> `descriptor::host::remapped` (:7406),
  `tile_lists::let_go` (:7409), `inplace::views_gone` (:7411), `inplace::title_memory_freeing`
  (:7413) -> `placeonion::freeing` + `placegarlic::freeing` + `shadow::in_place_let_go`
  (inplace.rs:187-192). `in_place_let_go` (shadow.rs:10407-10436) removes placed Shadows from
  LOOSE and buffers and `host::retire`s them.
- L0 heap let-go (`l0_dma_let_go`, shadow.rs:1736-1819): marks `gone` (:1756), waits
  `L0_IN_LAYOUT`->0 (:1770), the prompt fence (:1781-1786), then `FINISHED >= let_go_target`
  (STARTED+queued, :1790/1827/1832), takes the slots (:1803); on timeout retires the heap and
  the title's mapping call fails/retries (:1808-1813). This is the PB-8 pre-remap borrower
  pattern: an in-flight flight keeps the heap to its fence.
- Free (`title_virtual_free`, xmem.rs:2698): `title_memory_freed` (:2722, watch.rs:7176),
  `title_memory_protection_freed` (:2731), `untrack_virtual` (:2734), `lowprivate::released`
  (:2739). In-place heaps otherwise block the title's VirtualFree/VirtualProtect with error 87
  (inplace.rs header; MEM-A31 code map) until let go.

GAP A (PB-4, ORDER 1): registry removal is immediate, but it does NOT invalidate an
outstanding `Arc<Shadow>` a consumer cached BEFORE the remap. A descriptor slot holds the
host resource "while the slot does" (descriptor/host.rs:298); `view_home` (:1811-1829) and
`buffer_copy` (:4543-4555) cache `Arc<Shadow>`; a deferred `Step::Refresh(shadow,..)` and a
flight's `back` list hold Arcs. After `in_place_let_go` removes the registry entry, a NEW
lookup makes a fresh copy against the new backing, but a cached Arc still names the OLD
placed heap over the OLD pages. Nothing stamps the backing generation on it, so the stale
use is not DETECTED at the consumer; it relies on every range-based pass (descriptor
`remapped`, the resource sweep) firing. The resource sweep is OFF by default
(`VICTORY_SWEEP_UNMAPPED`, resource.rs:2255), so placed TEXTURE copies whose source unmapped
are not let go by the sweep (they idle out later, idle_gate :2292). Handle-value reuse and
page-number recycling are address-key collisions the hooks handle at creation/remap but no
generation stamps detect at use.

GAP B (PB-12/PB-18, ORDER 2): the settle wait is per-SUBMISSION, not per-allocation
(sec 5). It is gated by the last overlapping writer across ALL the submission's refreshes,
and because landings are in line order it includes every earlier flight's card execution and
landing, related or not.

---

## 2. ORDER 1: remap-path enumeration (every path that changes which physical pages back a guest address range)

All CODE at 8c2ad1e. "gen++" = the design increments the backing generation there.

| # | Path | Site | What changes | Today's invalidation | Design |
|---|---|---|---|---|---|
| R1 | XMemMapPhysicalPages (map over mapped / NULL unmap) | xmem.rs:1586; unmap :1637; map :2398 | the pages backing [base,base+n*PAGE) | title_memory_unmapping/remapped -> title_memory_changed -> in_place_let_go; REMAP_EPOCH++ | gen++ per affected backing run; stamp new placement |
| R2 | map_kept shortcut (map_first) | xmem.rs:1626-1631, 1694-1740 | only the changed middle pages; ends kept | same hooks for the changed range (:1720-1722) | gen++ only for changed pages; kept pages keep their gen (PB-17 no-op keeps the record) |
| R3 | XMemMapPhysicalPagesScatter | xmem.rs:1744; scatter :1997 | one page per address; NULL/0 unmaps | per-page map/unmap hooks | gen++ per changed page |
| R4 | map_alias / map_aliases (CopyPageMappingsX, GPU page-table copy) | xmem.rs:1861/1908; queue.rs copy_page_mappings | destination GPU tables; CPU view registered | title_memory_view/remapped (MEM-A22 code map: runs at call time, VIOLATES queue order) | gen++ for the destination backing; count the timeline violation (existing) |
| R5 | XMemAllocatePhysicalPages (create) | xmem.rs:1040; Section Arc :1086; table.pages.insert :1107 | new section, new pages | title_memory_section (handle-reuse retain :410-417) | new backing starts at gen 1 (or a fresh monotonic id); handle reuse never reuses a gen |
| R6 | XMemFreePhysicalPages (free pages; views stay readable until unmapped) | xmem.rs:1139; remove :1147; Section::drop :771 | page numbers removed; section dropped when last Arc goes | title_memory_section_gone (:784); MEM-A21 SILENT (views stay) | gen++ (retire) for the freed pages; a view still mapped keeps the OLD gen until unmapped (fail-closed) |
| R7 | title_virtual_free (VirtualFree release/decommit) | xmem.rs:2698; title_memory_freed :2722 | the allocation's pages go | guard clear; in-place heaps block with 87 until let go | gen++ (retire); let go placed resources before the host free |
| R8 | lowprivate make/clear (private run <-> views) | watch/lowprivate.rs:167 (l0_dma_let_go); xmem.rs:1621/1650 | the run's backing form changes | l0_dma_let_go marks gone, waits flights, takes slots | gen++ for the run; the writer record invalidated (sec 7) |
| R9 | commit / show / split (placeholder mechanics) | xmem.rs:2470/2430/2417 | commit backs pages; split cuts a placeholder | commit_shown; split is a no-op on content | commit does NOT change which pages back a range (no gen++); split of a placeholder keeps the standing run's gen (PB-17) |
| R10 | page-number recycling | xmem.rs:836/849-869 | a freed NUMBER reissued to a new section | Pages table maps number->new Slice | the new section gets a NEW gen; a stale lookup by number resolves to the new gen and is refused (PB-4 handle reuse) |

Paths that do NOT change the backing (no gen++): a protection call (VirtualProtect / GPU
bits) changes the CLASS, not the pages (memclass GENERATION handles the class cache);
placeholder coalesce inside a reservation is a no-op that KEEPS the standing run's record
(PB-17, xmem.rs:2712-2714). The design must not bump gen on these (it would refuse every
GPU-RO run, the PB-17 reversal finding).

---

## 3. ORDER 1: the generation and invalidation rule

### 3.1 The record
A backing allocation is identified by `(section_identity, gen, page_offset)` (PB-1). The
design adds a monotonic `gen: u64` per backing run, held where the run is recorded:
- HLE: extend the backing record beside `Slice` (a per-Section or per-run generation; the
  Section Arc identity already distinguishes objects, the gen distinguishes REUSE of the
  same address/handle/number). `slice_at` returns the gen with the Slice.
- GPU: a small registry `BackingGen` keyed by the run's address span (or by section handle +
  offset), holding the current gen. Bumped on R1-R8/R10 (sec 2). Read by every consumer
  before it uses a placed resource.

A PLACED RESOURCE records the gen it was created against:
- `InPlace` gains `gen: u64` (shadow.rs:199-202); `Shadow::placed`/`placed_card`
  (:6204/6222) stamp it from the registry at open.
- `L0Dma` gains `gen: u64` (shadow.rs:1124); `try_open_low_l0_dma` (:1356) stamps it.
- `placeonion::Placement` / `placegarlic::Placement` gain `gen`; `placed_for`
  (:386/407) stamps the returned `Placed`.
- A cached translation (descriptor slot's host resource, `view_home`/`buffer_copy`) records
  the backing gen beside the existing view generation.

### 3.2 What increments it
Every sec-2 path that changes which physical pages back a guest address range (R1-R8, R10).
NOT protection calls, NOT placeholder coalesce, NOT commit (R9). The increment happens
under the mapping lock (the same lock `title_memory_remapping_in` holds), BEFORE the new
pages are shown, so a consumer that reads the gen after the remap sees the new one and a
consumer that read it before sees a stale one.

### 3.3 What reads it, and the invalidation rule
On remap, every placed resource whose recorded gen != the current gen for its backing is
STALE. A stale resource must be refused, retired or rebuilt BEFORE it can be used:
- REFUSE: a consumer about to use it (bind, refresh, record a copy, land) checks the gen;
  mismatch -> fail closed to the copy path (PB-11), never read the old backing.
- RETIRE: the registry entry is removed and the heap/buffer `host::retire`d (queue order,
  PB-8); an in-flight borrower keeps it to its fence (sec 3.4).
- REBUILD: a new lookup makes a fresh placement against the new gen.

### 3.4 The pre-remap borrower (PB-8, the subtle part)
Generation invalidation refuses NEW uses and new lookups; it does NOT retire an in-flight
borrower early. A flight already laid out against the old heap keeps its backing until its
fence (the `l0_dma_let_go` pattern: mark gone, wait `L0_IN_LAYOUT`->0 and `FINISHED >=
target`, then take). The gen stamp on the borrower is the OLD gen; the borrower is exempt
from the stale check until its flight retires. A NEW lookup after the remap sees the NEW
gen. This is exactly PB-8: "a pre-remap borrower keeps its backing, a new lookup sees the
new one." The must-fail control injects a remap between layout and record and asserts the
laid-out flight still records its runs (the slot-gone fallback, host/send.rs:944-950, is the
existing behaviour for a let-go that wins the race; the gen design must not turn it into a
silent skip of the CURRENT submission's update, gap b5/3.2 in L5-REFINEMENT-1).

### 3.5 Consumer enumeration (a consumer that does not check is a FINDING)

| Consumer | Site | Checks today | Design check |
|---|---|---|---|
| registry lookup (find/find_any/peek/lookup_with) | shadow.rs:10465/10485/10495/10505 | address-keyed entry removed by in_place_let_go; new lookup rebuilds | stamp + gen check on the returned Arc; a cached Arc re-validated |
| placeonion/placegarlic placed_for | placeonion.rs:386; placegarlic.rs:407 | book keyed by address; freeing removes | placement gen stamped; placed_for refuses a stale gen |
| L0 send record (card_l0_dma) | host/send.rs:935/1022; shadow.rs:8383 | `gone` bool + slot Option; slot-gone fallback card_l0_again | gen check; a stale gen -> fail closed to the CPU copy for THIS submission (not deferred), closing gap b5 |
| descriptor slot cached host resource | descriptor/host.rs:298/1811-1829/4543-4555 | view generation + remapped() deferred pass (range-based) | backing gen beside the view gen; check before use, not only on the pass |
| deferred Step::Refresh(shadow,..) | host.rs run_deferred; refreshes_of :6241 | holds Arc; refresh at submit | gen check at refresh; stale -> rebuild |
| flight.back (Late::Run) landing | host.rs relay_land; shadow.rs land_card :8984 | retire holds to FINISHED | pre-remap borrower exempt to its fence (sec 3.4); landing of a stale backing refused for NEW flights |
| placed texture host copies (resource sweep) | resource.rs:2236/2255/2292/2301 | sweep_unmapped DEFAULT OFF; idle gate | FINDING: the sweep is off by default; gen stamp lets the idle gate refuse a stale source without the sweep |
| readable-span cache (card_steps) | watch.rs:7103; REMAP_EPOCH :7093 | global REMAP_EPOCH | per-allocation gen replaces the global epoch for the span cache (count first) |
| Shadow.ucls class cache | shadow.rs:6541-6557; memclass GENERATION | memclass gen (NOT bumped on pure remap) | FINDING (U_Lim): class comes from reservation protection which remap keeps (MEM-A15), so likely benign; the count stage measures whether a remap ever changes the class without bumping memclass gen |
| ringbook live_pages | ringbook.rs:564 | per-chunk epoch, observer | not a placed-resource consumer; the backing gen is separate from the ring epoch |

### 3.6 What PB-4 requires vs what Slice{Arc<Section>,index} guarantees
PB-4 requires: generation changes on destroy/recreate/unmap/remap/page replacement; stale
lookups invalidated; handle reuse never turns an old home into a new backing.
Arc identity DOES give a generation-like guarantee for FRESH HLE lookups: a new allocation
is a new Arc (`Arc::ptr_eq` distinguishes, xmem.rs:1666/1681), and `slice_at` always returns
the current Arc, so a lookup AFTER a remap sees the new section. It does NOT give:
(a) a monotonic generation readable by GPU-side consumers to detect a stale CACHED Arc
(the registries are address-keyed; the Arc holds no gen);
(b) protection against HANDLE-VALUE reuse (Windows reissues HANDLE numbers; inplace handles
it at creation, but a placed heap opened on the old handle is not stamped);
(c) protection against page-NUMBER recycling collision (R10);
(d) invalidation of outstanding Arc holders (descriptor slots, flights, deferred steps) —
registry removal does not invalidate them.
So Arc identity discharges pb4_gen for fresh lookups only, NOT for cached consumers or
handle/number reuse. Whether it FULLY discharges pb4_gen is UNKNOWN (L5-CORRESPONDENCE-1
P3); the explicit gen closes (a)-(d) and makes the stale use DETECTABLE. The must-fail
control (sec 8) is the injected place-remap-use sequence.

---

## 4. ORDER 2: what the current settle waits for (CODE, precise)

- `wait_for_other_writers` (host.rs:11415-11453): collects `flights` = EVERY `Late::Run`
  flight in the line (:11418-11425), computes `needed = flights_to_land(&flights, refreshes)`
  (:11426, the last needed writer's index, :6216-6236), then
  `relay_wait(WHY_READ, |line| writers_landed(&line.by_copy, &line.written, refreshes))`
  (:11439) under the submission lock.
- `writers_landed` (:5450-5452) = `refreshes_under_others(by, written, refreshes, true)
  .refreshes == 0`: NO refresh of the submission is under ANY other copy's in-flight writes.
- `relay_wait` (:7079-7110): loops on the `LINE_LANDED` condvar until the predicate holds;
  counts the wait as a settle (`drain::settled`, :7104).
- `refreshes_under_others` (:5408-5446) / `under_others` (:5341-5380): for each refresh
  (copy id, span, from, to), finds the OTHER copies whose declared `back` ranges overlap
  [from,to) and are still in the line (`by`/`written`).
- The wait set = every flight whose declared writes overlap ANY refresh of the submission.
  It is FRAME-WIDE rather than per-allocation for two reasons:
  1. The predicate is over ALL the submission's refreshes at once: one untellable piece
     refuses the whole plan (from_writers_checked :11574, plan_holds :5976), and the wait
     lasts until EVERY refresh is clear, i.e. until the LAST overlapping writer across all
     refreshes lands. A refresh of A is gated by a writer of B if B's writer is later.
  2. Landings are in LINE ORDER (relay_land; `flights_land_in_the_order_they_were_sent`),
     and the card executes in QUEUE ORDER. So waiting for the last needed writer's landing
     includes EVERY earlier flight's card execution and landing, related or not.
- Why it is correct today: after the writer lands, title memory = merge(card, before, title)
  (CP-A14), and the refresh re-asks and copies title memory (LD-A1). The wait protects OUR
  host copies, not a title read; the kit is SILENT on host shadow copies (SETTLE-10MS-1 sec 4).

MEASURED (PERF-LAUNCH-1, run 20261202-230323, shop, UB=0): ~0.96 waits/frame, 7.0 ms
(p90 8.4), ALL title-wrote with only U6 pieces (writer still in the air); ~2.7 pieces,
4.0 KB/frame; split card 6.7 ms + landing 0.3 ms. SETTLE-COMPARE-COZ-1 (run 20261202-201643):
8-9.3 ms, C5 card 7.8-8.85 ms. The wait is 4 KB needing a GPU result still being computed.
Critical path UNKNOWN (title hooks saw 0 waits; the submitting thread runs ~20 lists behind
the title, so the wait may not hold the title).

---

## 5. ORDER 2: the per-allocation writer/fence record and the scoping rule

### 5.1 What identifies a GPU writer
A GPU writer is a FLIGHT = one `Host::submit` (its `STARTED` number, host.rs:104/11939),
its `Late::Run` entry in the line, its declared `back` ranges (`CopyWrites{copy: shadow id,
span, ranges}`), and its FENCE VALUE (the submission number; `queue.Signal` after
`ExecuteCommandLists`; `FINISHED` stores it at card_done, host.rs:105/10625/11356/12405).
The CPU landing edge is separate: the flight's position in `line.landed_items`
(:7155/7164), cleared from `by`/`written` when relay_land merges it.

### 5.2 The record (SHARED CO-OWNED AllocRecord v1, orders 1+2+3)

<!-- BEGIN SHARED-RECORD v1 (verbatim-identical in ALLOC-VERSION-WAIT-DESIGN-1.md sec 5.2
     and LATE-UPLOAD-RACE-DESIGN-1.md sec 5; any change edits BOTH or it drifts) -->

One entry per BACKING ALLOCATION. Key (MANDATED, per-backing, NOT per-copy):
`(section_identity, generation, page_offset)` [PB-1; page_offset = the 64 KiB page within the
section]. The former "or by shadow id + gen" alternative is WITHDRAWN (X-2 / A-P2-3): it is
per-COPY and would NOT unify two host copies aliasing one backing, missing the cross-copy
hazard order 2 exists to catch. The same-copy exclusion survives as a per-refresh FILTER, not
as the key (below).

```
AllocRecord {
  generation: u64,                        // ORDER 1 owns: PB-4; bumped on destroy/recreate/unmap/remap/page-replace (R1-R8,R10), NOT on protection/commit/coalesce (R9)
  last_writer_flight: Option<FlightRef>,  // ORDER 2 owns: latest flight that DECLARED a GPU write to this backing (card-home OR placed); FlightRef = (flight id, writer kind)
  writer_fence: FenceRef,                 // GPU edge: FenceRef = (fence_id, value); fence_id names the submission fence (FINISHED, host.rs:766) OR the prompt gear fence (l0_prompt_completed, host/send.rs:403/407) for a P9 prompt flight
  writer_landing: LandingMark,            // CPU edge: Relay(mark) for a card-home writer (line.landed_items >= mark, host.rs:4846/7155/10650); InPlaceAtFence for a PLACED writer (the shader store is in title memory at execution, so the CPU edge coincides with the GPU fence; no relay landing)
}
```

This is the FOUR-FIELD shape the brief orders (X-1): it carries the CPU landing edge
(`writer_landing`) the three-field consumed record lacked, so a waiter can never proceed after
the GPU fence but before the CPU landing it needs (the PB-7 must-fail). `writer_range` is NOT a
fifth field: the writer's declared ranges live in the flight's declaration (`flight.back` /
`CopyWrites.ranges`, built by `declared_writes` host.rs:8857 from `Step::GpuWrite`). A waiter
intersects those ranges with the refresh span and applies the SAME-COPY PER-REFRESH FILTER
(`under_others` host.rs:5340; own-range subtraction 5360-5374): a refresh of copy A skips A's
OWN declared ranges but waits on ANOTHER copy's write to the same backing. That is what makes
the per-backing key unify aliases (X-2) without over-waiting on a copy's own writer (A-P2-3).

Resolution (ALLOC sec 5.3): a refresh that READS TITLE MEMORY needs the CPU edge (LD-A1); a
card-served refresh needs the GPU edge. Card-home writer: GPU edge = `FINISHED >=
writer_fence.value` (fence_id = submission); CPU edge = `line.landed_items >=
writer_landing.mark`. PLACED writer: the write is in title memory at execution, so BOTH edges
resolve at the writer's fence (submission FINISHED or prompt gear fence per fence_id). P9
prompt flight: fence_id is the prompt gear fence, NOT the submission FINISHED; resolving only
FINISHED would proceed before the prompt copy executed (the P9 must-fail, ALLOC T15 / LATE MF12).

Invalidation (X-3, CONFIRMED CORRECT by the refute, KEPT, not redesigned): a remap that bumps
`generation` MUST retire the writer entry atomically under the mapping lock with the gen++
(ALLOC sec 7). The pre-remap borrower (PB-8, ALLOC sec 3.4) keeps its OLD record and OLD backing to its
fence; a NEW lookup sees the new gen. The late-upload fix relies on this invalidation; it does
not re-implement it.

Population (A-P1-2 / L-P1-2, CORRECTED): the GPU-write declaration that feeds the wait is
`gpu_writes` (shadow.rs:6314) -> `defer_gpu_write` (host.rs:13677) -> `Step::GpuWrite` ->
`declared_writes` (host.rs:8857) -> `flight.back`. `Shadow::writing` (shadow.rs:6581) is the
REFRESH-side pending/snapshot book, a DIFFERENT book, and it ALSO early-returns for placed
copies (6582). `gpu_writes` RETURNS EARLY for a placed copy (6320-6323; the committed comment
says the aliasing copy "is not told: the card's writes are not seen by write watching"). So
NEITHER book populates placed-copy GPU writes today. The former cite "writing/gpu_writes ->
pending/flights.declare, shadow.rs:6581-6603" is WITHDRAWN as the population source (wrong
book, and blind to placed). A NEW placed-copy declaration path is required (ALLOC sec 5.2b). Until
it is built, the record and the interim settle cover NON-PLACED CARD-HOME writers ONLY;
placed-copy writers are counted separately and are NOT gated. This is exactly the mechanism
PB-13 forces for the writes it CAN declare: a GPU DMA write sets no CPU dirty bit (MEASURED,
card canary, the only H_Lim), so the watch cannot see it; the declaration is the record. The
declaration is I_Lim bookkeeping (our choice), NOT a way around the H_Lim watch floor.

<!-- END SHARED-RECORD v1 -->

### 5.2b The NEW placed-copy GPU-write declaration path (A-P1-2 / L-P1-2, the uncovered hazard)

The cross-copy aliasing hazard order 2 exists to catch: a PLACED copy P (onion/garlic/L0 home)
whose shaders write title memory in flight F, and a NON-PLACED copy B aliasing the SAME backing
refreshed by a later submission. Today `gpu_writes` returns early for P (shadow.rs:6320), so
P's write is in NO `flight.back`; `under_others` (host.rs:5340) never sees it; B's refresh reads
pre-F title bytes and is ungated. The smallest fix (I_Lim, our bookkeeping):

- At DECLARE time, for a placed copy, BEFORE the early return at shadow.rs:6320, record the
  flight + declared range into the per-backing AllocRecord with writer kind = placed,
  `writer_landing = InPlaceAtFence`, `writer_fence` = the flight's fence (submission FINISHED,
  or the prompt gear fence if the placed write rides a P9 prompt list). The placed copy still
  has NO fetch/land (its shaders write title memory directly); the record exists ONLY so an
  aliasing copy's refresh/upload waits on F's fence before reading/writing the shared backing.
- The declaration is keyed per-BACKING (section,gen,offset), so P and B resolve to ONE entry.
  The same-copy per-refresh filter still applies: B's refresh waits on P's write (another copy),
  P's own refresh does not wait on itself.
- Cost: one record insert per placed declared range (the dispatches declare the same ranges
  thousands of times a frame; dedup by (backing,range) like `declare_once`, host.rs:8850).
  Counted in C0 (W2 placed-copy writers), not assumed free.
- This path does NOT exist in the baseline and is NOT built by the count stage. It rides V1
  (the generation registry stage) or a dedicated declaration stage. The LATE interim (ii)
  explicitly does NOT cover it (sec 5 LATE, X-4).
- Must-fail T12 `contract_pb13_placed_copy_writer_declared`: place P over backing K, declare a
  shader write to K in flight F (in air), refresh aliasing copy B over K. TODAY: B's refresh is
  ungated (gpu_writes early return) -> MUST FAIL (reads pre-F bytes). With the placed
  declaration: B's refresh waits on F's fence -> passes. Positive counterpart: a non-placed
  card-home writer is already gated by the existing `flight.back` (T8), proving the new path is
  specifically the placed gap, not a re-test of the existing mechanism.

### 5.3 How a waiter resolves "is the last GPU writer to THIS allocation done"
- GPU edge: `writer_fence` is a FenceRef (fence_id, value), not a bare number: for a
  submission flight, `FINISHED >= value` (host.rs:766 submissions()); for a P9 prompt flight,
  `l0_prompt_completed >= value` on the prompt gear fence (host/send.rs:403/407; the let-go
  already waits it separately, shadow.rs:1781-1786). Resolving only FINISHED for a prompt
  writer proceeds before the prompt copy executed (T15 must-fail).
- CPU edge: `writer_landing` is a LandingMark: `Relay(mark)` -> `line.landed_items >= mark`
  (host.rs:4846/7155, advanced in relay_land :10650); `InPlaceAtFence` (a PLACED writer, whose
  shader store is in title memory at execution) -> the CPU edge coincides with the GPU edge,
  resolved on the writer's fence_id. There is no relay landing for a placed write.
A refresh of A needs the CPU edge (it reads title memory = the landed value, LD-A1). A
card-served refresh (plan_from_writers, :11460) needs the GPU edge of the writer (the copy
queues behind it). The waiter compares the recorded mark, not the whole line. A waiter that
resolves ONLY the GPU fence for a card-home writer and then reads title memory proceeds
before the CPU landing: the exact PB-7 must-fail (T11, X-1). The four-field record exists so
that mistake is expressible as a test, not silent.

### 5.4 The scoping rule
A refresh or a landing for allocation A waits ONLY on A's last GPU writer's fence/landing
mark, not on unrelated writers. Concretely: replace the single submission-wide
`writers_landed(all refreshes)` predicate with a per-refresh resolution: a refresh of A is
ready when A's `writer_landing` is reached.

THE SUBMISSION SPLIT, SPECIFIED (A-P2-2; the refute correctly said "proceeds with the ready
refreshes" named no mechanism). A submission is ONE unit under the submission lock (CP-A18,
host.rs:10985 per the contract code map); its refreshes are CPU reads of title memory into
card buffers before the ONE `ExecuteCommandLists` call. The scoped wait does NOT split the
submission into two submits and does NOT reorder the card. It reorders the CPU READS inside
the one submission, all under the one lock, no second submitter:
1. resolve per-refresh readiness against the per-backing records (CPU edge for a title read);
2. read the READY refreshes' title bytes now (each with its re-ask, CP-A25 duty preserved);
3. wait ONLY for the not-ready refreshes' OWN writers (their recorded marks, not the line);
4. read the remaining refreshes' bytes (re-ask again after the wait, the HACKS1 P0-1 duty);
5. record and submit the ONE unit.
Cost: the ready reads happen before the wait instead of after (no extra copy); the wait itself
shrinks only by the unrelated writers' LANDING time, never by card time (sec 5.6). HONEST
CONCESSION: for the MEASURED case (PERF-LAUNCH-1: all waits "title wrote", ~2.7 pieces, one
allocation under a writer) the card-served route is UNAVAILABLE (`plan_from_writers` returns
`Err(NotOnCard::TitleWrote)` at host.rs:11464-11466 because `watch::once()` is false), and with
W3 = 1 there is nothing to decouple: the step-2/3 reorder buys ~0. The decoupling prize is
realizable only when W3 > 1 (several allocations under writers in one submission) and is
UNKNOWN until C0 counts it. The build decision keys on W3 and the removable landing fraction,
NOT on card time (sec 6 decider, A-P1-1). Must-fail T14
`contract_alloc_wait_one_unit_split`: a submission with refresh A ready and refresh B under an
in-air writer reads A's bytes before B's writer lands, waits only on B's own writer, re-asks
before reading B, and issues ONE ExecuteCommandLists under ONE lock; MUST FAIL if it splits
into two submits, reads B before its writer's CPU edge, or drops the post-wait re-ask.
Correctness preserved:
- PB-12 (no lost write): A's refresh still reads A AFTER A's writer landed, so the merge's
  title-wins rule is intact.
- PB-18 / CP-A25 (ordering): the refresh still reads at submit or after the needed writer's
  landing; every title write before the submit call is seen (the re-ask is preserved).
- LD-A1: the refreshed bytes equal the landed value.
What it must NOT break:
- PB-8 queue-order retirement: the record is for WAIT SCOPING, never retirement authority.
  Landings still happen in line order; scoping the WAIT does not reorder landing.
- The pre-remap borrower (sec 3.4): a flight laid out against an old gen keeps its backing.
- The submission lock (CP-A18): the per-refresh resolution happens under the same lock; no
  second submitter.

### 5.5 The hard case: CPU and GPU both write A, and a GPU write sets no dirty bit (PB-13)
An allocation written by BOTH the CPU and the GPU: the watch sees the CPU stores (journal),
the declaration sees the GPU stores (pending/flights). The per-allocation record is
populated from the DECLARATION for the GPU side (PB-13: the watch names 0 for a DMA write).
A waiter on A resolves the GPU writer from the record, never from the watch. The landing
merge (safecopy::merge) stores only what the card changed; a title store after the last
refresh is protected by the skip list (card.dirty + sent.near) and the GPU_RO_LEAVES fix
(RING-PUTBACK-1). The record does NOT replace the merge; it scopes the WAIT. The lost-write
hazard (RING-PUTBACK-1, L5-REFINEMENT-1 3.3) is a separate landing-side fix; the wait scoping
must not widen it: a scoped wait that proceeds before A's writer landed would read pre-merge
bytes, so the CPU edge is mandatory for a refresh that reads title memory.

### 5.6 The prize, honestly (UNKNOWN until counted)
The measured settle is ~7-9 ms/frame dominated by CARD execution wait (card 6.7-8.85 ms,
landing 0.3 ms). Per-allocation scoping removes waiting on UNRELATED writers; it does NOT
make the card finish the needed writer's work sooner. Decomposition of the 7 ms:
- The needed writer's OWN card work: NOT removable by wait scoping (the card must compute
  the GPU result the 4 KB needs). This is most of the 6.7 ms (GUESS, fits "all U6, writer
  still in the air").
- Earlier UNRELATED flights' card execution that the needed writer queues behind (queue
  order): NOT removable by scoping the wait predicate either (the card runs lists in order;
  the writer's GPU work finishes only after earlier work). Removable only by reordering the
  card, which breaks PB-8/queue order. UNKNOWN share.
- The CPU landing of unrelated earlier flights included in the ordered landing: removable
  in principle by serving A's refresh from the card after A's writer's GPU fence
  (plan_from_writers route), avoiding the wait for unrelated landings. At most a fraction of
  the 0.3 ms landing part. UNKNOWN.
- Decoupling OTHER refreshes' writers (B, C) from A's wait: when the submission refreshes
  several allocations and only A is under a writer, the wait is already A's; when several
  are under writers, scoping lets A proceed without B's later writer. UNKNOWN share (the
  measured wait has ~2.7 pieces, so few refreshes are involved).
CLAIM: the prize is at most a fraction of the 0.3 ms landing part plus any multi-refresh
decoupling, NOT the whole 7-9 ms. The fraction of the measured wait on unrelated writers
versus the allocation's own card work is **UNKNOWN until counted** (sec 6). Do not claim the
whole 8-9 ms. (The 5-7 ms figure in SETTLE-WAIT-DESIGN-1 option (a') is a DIFFERENT lever,
dropping landed pieces from the plan, not per-allocation wait scoping; it is not this order's
prize.)

---

## 6. The count-only stage (measures the split before any behaviour change)

Switch `VICTORY_ALLOC_WAIT_COUNT=1` (launch, default off = byte-identical: no env read past
a OnceLock, no counter, no log line). Implies nothing; changes no plan, wait, copy or landing.
One frame line `alloc wait count per frame:` with:
- W1 waits by cause (title-wrote / replan-again / other), ms per wait (reuse SETTLE_COUNT's
  C5 split: card = wait start -> the relay's fence sighting of the last needed flight;
  landing = that sighting -> writers_landed).
- W2 per wait: the needed writer's OWN card time (its submit/fence -> its card-done),
  the EARLIER-UNRELATED flights' card time included in the wait (flights before the needed
  writer that overlap NO refresh), the landing time of unrelated earlier flights, and the
  fence-value gap (FINISHED at wait start vs the needed writer's fence). ATTRIBUTION ONLY
  for the two card components: they are NOT removable by scoping (queue order, PB-8, sec
  5.6) and are NOT build triggers (A-P1-1). The REMOVABLE component is the earlier-unrelated
  LANDING ms, reported separately.
- W2p placed-copy writers (A-P1-2): per wait, how many of the writers the predicate sees are
  non-placed card-home copies (in `flight.back` today) vs how many PLACED copies declare
  writes to the same backings that `flight.back` does NOT carry (the gpu_writes early return,
  shadow.rs:6320). Counted from the placed declarations the count stage observes at declare
  time (read-only bookkeeping, no gating). Without this split W2/W3 UNDERCOUNT the writers
  and flatter the lever. The in-game rate of the placed cross-copy hazard is UNKNOWN (U_Lim).
- W3 refreshes per wait, distinct allocations refreshed, how many refreshes are under a
  writer vs clear; the share of waits where ONLY ONE allocation is under a writer (scoping
  buys nothing) vs SEVERAL (decoupling could buy).
- W4 pieces per class (reuse SETTLE_COUNT's U2/U3/U4/U5/U6); KB.
- Positive control: a planted wait where the needed writer is the ONLY flight (W2
  earlier-unrelated = 0) vs one with many unrelated earlier flights (W2 earlier-unrelated >
  0); the counter must distinguish them (a fold test, sec 8).
Decider (REWRITTEN, A-P1-1; the former "W2 earlier-unrelated card + landing" trigger is
WITHDRAWN: sec 5.6 proves the earlier-unrelated CARD execution is NOT removable by scoping
(queue order, PB-8), so keying on it would green-light W1 on a non-removable component):
build the scoped wait (W1 stage) ONLY IF the REMOVABLE parts are resolved and non-trivial:
- (i) W2 earlier-unrelated LANDING ms (NOT card) is a resolved non-trivial share of the wait
  (resolved = the CI excludes 0 at the run's noise floor, PERF-LAUNCH-1 ~0.4-1.2 ms), OR
- (ii) W3 several-allocations-under-writers share is non-trivial AND the step-2/3 read-reorder
  (sec 5.4) can decouple them within the one submission (the decoupling prize, UNKNOWN until
  counted; for the measured all-title-wrote single-allocation case it is ~0).
W2 earlier-unrelated CARD and W2 own-card are counted for ATTRIBUTION and reported, but are
NOT build triggers. If the wait is almost all card work (own-card + earlier-unrelated card ~
total) and the removable landing fraction is ~0 and W3 ~ 1, scoping buys ~nothing and the
order is PARKED at I_Lim (the card execution is the ceiling on the prize, not an impossibility
of scoping), with the refuse-less / landed-drop lever (SETTLE-WAIT-DESIGN-1 a') as the separate
candidate. The removable fraction is UNKNOWN until C0 (sec 5.6). Must-fail T13
`contract_alloc_decider_removable_only`: a fold that plants a wait whose earlier-unrelated
component is ALL card (landing ~0, W3 = 1) MUST NOT green-light W1; the former card+landing
decider DOES green-light it (the failing case). Counterpart: a fold with resolved
earlier-unrelated LANDING ms (or W3 > 1 decouplable) DOES green-light. A decider that cannot
distinguish these two folds is the bug A-P1-1 named.

Switch `VICTORY_ALLOC_GEN_COUNT=1` (launch, default off = byte-identical) for ORDER 1's count:
- G1 remap events per path (R1-R10), per frame.
- G2 placed resources outstanding at each remap (Shadow.place, L0Dma.slot, placeonion/garlic
  placements, descriptor cached Arcs, placed texture copies).
- G3 stale-use attempts: a consumer about to use a placed resource whose backing gen would
  mismatch (count only, no refusal); split by consumer (sec 3.5).
- G4 remaps under flights in the air (GX-A31 SILENT count); freed-while-mapped (MEM-A21).
- G5 handle-value reuse events (title_memory_section retain fires), page-number recycling
  events (R10).
- Positive control: an injected place-remap-use sequence must register a G3 stale-use attempt
  (a test, sec 8); a remap with no placed resource registers G2 = 0.

G3 STAGING, RESOLVED (A-P2-1): computing a gen mismatch requires the gen stamping that sec 10
puts in V1, not C0. Resolution: C0 builds the gen registry READ-ONLY. It stamps `InPlace.gen`
/ `L0Dma.gen` / `Placement.gen` at open and bumps the backing gen on the remap paths (sec 2),
but NO consumer refuses and NO title-visible byte changes; G3 reads the stamp and counts the
would-mismatch. So the registry EXISTS in C0 (read-only), and V1 adds the consumer refusal on
top. Off = byte-identical either way (off = no registry, no stamp, no counter, no log line).
The ON arm is host bookkeeping only. Must-fail T16 `contract_g3_readonly_registry_no_refusal`:
with ALLOC_GEN_COUNT on, an injected place-remap-use registers G3 > 0 but the use is NOT
refused and the output bytes equal the off arm; MUST FAIL if C0 refuses or changes a byte (that
is V1 behaviour leaking into the count). Counterpart: V1 (ALLOC_GEN on) refuses the same
sequence (T1). This pins the staging boundary the refute said was unspecified.

COUNT-ONLY SAFETY / OVERHEAD (A-P2-4 / L-P2-3): both count arms are byte-identical OFF (no env
read past a OnceLock, no counter, no log line) and change no title-visible byte ON. "Byte-
identical" is about output BYTES, not timing. The ON arm adds registry reads/stamps (gen count)
and per-wait record reads + the placed-declaration observation (wait count): CPU overhead,
UNKNOWN vs the baseline, stated not hidden. No counter requires a behaviour change to produce
its number (the gen stamp is a write to OUR registry, the wait read is a read).
CARRIED CORRECTION (STEP1-COUNT-BY-BLOCK-DESIGN-1 rev 3, B-P0-1 / RECHECK F1; the former parenthetical
"`watch::writes` watch.rs:1918 reads the journal/kernel, it does not reset bits at ask time" is WITHDRAWN,
it is FALSE on the uncovered path): `watch::writes` (watch.rs:1918) is `writes_with(..., standing=true)`
(:1919); in `writes_with` (:1925) a range is answered from the journal ONLY while answer_ahead (:353)
covers it (:1929), or it is owned (:1933), or it was guarded && published (:1937). A range OUTSIDE that
coverage falls through to Asking::hold (:1967) and kernel_written (:1971) -> kernel_written_in (:718),
which calls GetWriteWatch with WRITE_WATCH_FLAG_RESET=1 (:720/:734): a STATE-CHANGING call that RESETS the
write-tracking bits and then journals what it saw (note_found :369). So a wait-read that re-asks an
UNCOVERED range is NOT a pure read; it can clear a title write that races the count's own GetWriteWatch,
and the next refresh copies FEWER bytes (the exact hazard the count must not add). REPLACEMENT: any ALLOC
count arm that re-asks the watch uses the no-RESETTING `writes_peek` (STEP1 2.10): tier-1 answers from the
journal purely (extending the existing `asked` reader, watch.rs:1891, all three paths incl. published);
tier-2 for an uncovered write-watched range runs ONE GetWriteWatch flags=0 walk (NON-resetting, no journal
note, no asking advance), coalesced per reservation per frame to bound the 30-70 us cost (code comment
:867-870). flags=0 reads the dirty set WITHOUT clearing it (RESET is the only state-changing flag), so
byte-identity is preserved. The block is enforced by `block_count_observer_no_resetting_call` wired to the
real re-ask site (a RESETTING call in any count arm FAILS). The ALLOC C0 wait-read uses this peek wherever
it re-asks; until this correction is in the arm's code it is BLOCKED from the count batch. Do NOT claim a
perf win from the count arm; the count overhead is measured against the baseline like
PERF-LAUNCH-1's census (~15k calls/frame, overhead UNKNOWN). The G3 read-only registry is the
one place a count needs a structure built first; it is resolved above.

Run: one UB=0 launch, the PERF-LAUNCH env + ALLOC_WAIT_COUNT=1 + ALLOC_GEN_COUNT=1, shop
front, two play phases; the answer is the two count lines in ~3 minutes; stop then. Agents
never launch or wait on a run; MAX judges it. The ROAD spot is a judgement arm for the picture
goals (sec 11), not required for the C0 rate count.

---

## 7. How the two orders interact

A remap that increments the generation MUST also invalidate the per-allocation writer/fence
record, or a waiter could wait on a fence for a backing that no longer exists.
- The writer record is keyed by backing identity (section,gen,offset) (ORDER 1). On remap,
  gen++ retires the OLD record; the NEW backing starts with no writer (or the new placement's
  declared writer). A waiter holding an OLD writer_fence must NOT wait on it after the gen
  changed: it re-resolves against the new backing (which may have no writer, so no wait).
- The pre-remap borrower (sec 3.4) is the exception: a flight already laid out against the
  old gen keeps its old writer record and its old backing to its fence (PB-8). Its waiter
  (the let-go) waits on the OLD fence correctly, because the old backing is still alive
  (the heap is held by the flight's Arc until retire). The gen invalidation refuses NEW
  uses, not the in-flight borrower's own wait.
- Concretely: `l0_dma_let_go` (shadow.rs:1736) already waits `FINISHED >= let_go_target`
  (STARTED+queued) before taking the slots. The design's writer record makes this
  per-allocation: the let-go waits on the OLD backing's last writer fence, and the gen++
  ensures no NEW run is laid out against the old backing after the remap. The slot-gone
  fallback (host/send.rs:944-950) is the race where the let-go wins before record; the gen check
  at record turns it into a fail-closed CPU copy for THIS submission (closing gap b5), not a
  deferred stale send.
- The shared record: the co-owned AllocRecord v1 (sec 5.2, stated identically in the
  late-upload design), one per-backing entry carrying {generation, last_writer_flight,
  writer_fence, writer_landing}, keyed (section_identity, generation, page_offset). ORDER 1
  owns generation and its invalidation; ORDER 2 owns last_writer_flight/writer_fence/
  writer_landing and the scoped wait; ORDER 3 (late-upload) consumes the same entry for its
  upload wait and landing ordering. The remap path (sec 2) bumps gen AND retires the writer
  entry atomically under the mapping lock, so a waiter never sees a new gen with an old writer
  (X-3, confirmed correct by the refute, kept). The placed-copy declaration (sec 5.2b) rides
  this same entry with writer kind = placed and writer_landing = InPlaceAtFence.

---

## 8. Must-fail controls (each has a case that MUST fail)

ORDER 1:
- T1 `contract_pb04_remap_invalidates_stale_placed`: place a resource over backing B (gen g),
  remap B's pages (gen g+1), use the resource. The gen check REFUSES (fail closed to copy).
  MUST FAIL with the gen check removed (the stale resource is used). Detector: the G3
  stale-use counter + a unit test asserting the refusal. Injected sequence: allocate a
  private run, place_part over it, record the gen, XMemMapPhysicalPages new pages over the
  same address, then lookup_with/card_l0_dma -> assert refusal.
- T2 `contract_pb04_handle_reuse`: free a section (CloseHandle), allocate a new section that
  gets the SAME handle value, place over the new backing. A cached Arc from the old placement
  is refused (gen mismatch). MUST FAIL if the gen is keyed by handle alone (the old home
  resolves as the new backing). Positive control: the new placement's gen differs.
- T3 `contract_pb08_borrower_keeps_backing`: lay out a flight against gen g, remap to g+1
  before record. The flight still records its runs against the old heap (held to its fence);
  a NEW lookup sees g+1. MUST FAIL if gen invalidation retires the in-flight borrower early
  (the flight's copy is dropped) or if a new lookup sees g.
- T4 `contract_pb04_page_recycle`: with VICTORY_PAGE_RECYCLE=1 at the limit, free a page
  number, reissue it to a new section. A stale lookup by number resolves to the new gen and
  is refused. MUST FAIL if the number alone is the key.
- T5 off = byte-identical: ALLOC_GEN_COUNT and the gen switch unset: lookup_with/placed_for/
  card_l0_dma outputs identical to today over 2,000 random remap sequences; no new log line.
  MUST FAIL with the switch forced on in one case.

ORDER 2:
- T6 `contract_pb12_waiter_proceeds_only_after_own_writer`: a refresh of A whose last GPU
  writer is still in flight (FINISHED < writer_fence, landed_items < writer_landing). The
  scoped waiter MUST NOT proceed. MUST FAIL with the fence check removed (proceeds while the
  writer is in the air -> reads pre-landing bytes, a lost write). Detector: a unit test that
  plants an in-flight writer and asserts the wait holds; the W2 counter.
- T7 `contract_alloc_wait_unrelated_counted`: a waiter that still blocks on an unrelated
  writer (a flight before A's writer that overlaps no refresh) is COUNTED (W2
  earlier-unrelated > 0). MUST FAIL if the counter ignores unrelated flights (a fold test
  with a planted unrelated flight). This is the positive control for the prize measurement.
- T8 `contract_pb13_dma_writer_declared`: a GPU write to A with the watch bit 0 (PB-13). The
  writer record still names the flight (from the declaration). MUST FAIL if the record reads
  the watch (names 0, the waiter proceeds early).
- T9 `contract_alloc_wait_scoped_byte_exact`: after the scoped wait, A's refreshed bytes equal
  the landed value (LD-A1), and a title store after submit survives (PB-12). MUST FAIL if the
  scope skips A's own writer's landing.
- T10 off = byte-identical: ALLOC_WAIT_COUNT unset: wait_for_other_writers/relay_wait/
  writers_landed behaviour identical to today; no new log line. MUST FAIL with the switch
  forced on.

NEW for the refute (each answers a named finding; the must-pass counterpart is stated):
- T11 `contract_pb07_four_field_cpu_edge` (X-1): a card-home writer's GPU fence is retired
  (FINISHED >= writer_fence) but its CPU landing is NOT (landed_items < writer_landing.mark).
  A refresh that reads title memory MUST NOT proceed. MUST FAIL with the three-field consumed
  record (no writer_landing): the waiter resolves only the fence and reads pre-merge bytes (the
  PB-7 must-fail). Counterpart: the four-field record holds the refresh until the CPU edge; a
  card-served refresh (GPU edge only) correctly proceeds at the fence.
- T12 `contract_pb13_placed_copy_writer_declared` (A-P1-2 / L-P1-2): sec 5.2b. Placed copy P's
  in-air GPU write to backing K; aliasing non-placed copy B's refresh. MUST FAIL today
  (gpu_writes early return 6320, B ungated). Passes with the placed declaration. Counterpart T8
  (non-placed card-home writer already declared) proves the gap is specifically placed.
- T13 `contract_alloc_decider_removable_only` (A-P1-1): sec 6 decider fold. Card-only
  earlier-unrelated (landing ~0, W3=1) MUST NOT green-light W1; the former card+landing decider
  does (failing case). Counterpart: resolved earlier-unrelated LANDING ms or W3>1 green-lights.
- T14 `contract_alloc_wait_one_unit_split` (A-P2-2): sec 5.4. A ready, B under writer: read A
  first, wait only B's own writer, re-ask, read B, ONE ExecuteCommandLists under ONE lock. MUST
  FAIL on two submits, on reading B before its CPU edge, or on a dropped post-wait re-ask.
- T15 `contract_p9_prompt_fence_ordering` (L-P2-1, shared with LATE P9): a prompt flight
  (host/send.rs:365-414) declares a write to range R on its OWN gear fence; a later main-list
  retry upload to R must wait on the PROMPT fence (l0_prompt_completed), not the submission
  FINISHED. MUST FAIL if the waiter resolves only FINISHED and proceeds before the prompt copy
  executed. Counterpart: a submission-fence writer resolves on FINISHED correctly.
- T16 `contract_g3_readonly_registry_no_refusal` (A-P2-1): sec 6 G3 staging. ALLOC_GEN_COUNT on:
  injected place-remap-use registers G3>0, use NOT refused, bytes equal off arm. MUST FAIL if C0
  refuses or changes a byte. Counterpart: V1 (ALLOC_GEN on) refuses (T1).
- T17 `contract_pb01_per_backing_key_unifies_aliases` (X-2 / A-P2-3): TWO card-home copies A, B
  aliasing ONE backing K (different shadow ids). A writer to K declared through A must gate B's
  refresh (per-backing key unifies them); B's refresh must NOT wait on B's OWN writer (same-copy
  per-refresh filter). MUST FAIL with the per-copy "shadow id + gen" key (B's refresh misses A's
  write to K) AND must fail if the same-copy exclusion is dropped (B over-waits on itself).
  Counterpart: the per-backing key + filter passes both legs. This is the two-copies-aliasing-
  one-backing test the brief orders for X-2.

---

## 9. Kill sequences (the smallest fix)

- K1 stale placed resource used after remap (GAP A): the gen check at the consumer refuses.
  Smallest fix: stamp `InPlace.gen` / `L0Dma.gen` at open and check it in `card_l0_dma`
  (shadow.rs:8383) and `lookup_with` (:10505) before use; mismatch -> fail closed to copy.
  No registry rewrite needed for the first stage.
- K2 waiter waits on a fence for a backing that no longer exists (sec 7): on remap, retire
  the old writer entry under the mapping lock with the gen++. Smallest fix: the writer record
  keyed by (shadow id, gen); a gen mismatch clears the entry, the waiter re-resolves (no
  writer -> no wait).
- K3 waiter proceeds while A's own writer is in flight (T6): the CPU-edge check
  (landed_items >= writer_landing) before the refresh reads title memory. Smallest fix: keep
  the existing writers_landed predicate for A's own writer; scope only the OTHER refreshes.
- K4 slot-gone fallback leaves the CURRENT submission stale (gap b5, host/send.rs:944-950): the
  gen check at record turns the deferred re-dirty into a fail-closed CPU copy for THIS
  submission. Smallest fix: in the else branch, copy the run the CPU way (into self.memory)
  instead of only card_l0_again. (This is a correctness fix independent of the prize; it
  closes a CP-A25 duty gap. Count its rate first: G3/L0_NO_SLOT.)
- K5 placed texture copy whose source unmapped, sweep off (resource.rs:2255): the gen stamp
  lets the idle gate refuse the stale source without enabling the sweep. Smallest fix: stamp
  the placed texture's backing gen; idle_gate checks it. (Or enable VICTORY_SWEEP_UNMAPPED,
  but that is a behaviour change needing its own count; the gen stamp is narrower.)

---

## 10. Stages (one commit each, behind a switch, count-only first)

- Stage C0 (count only): `VICTORY_ALLOC_GEN_COUNT` + `VICTORY_ALLOC_WAIT_COUNT` (sec 6).
  Default off, byte-identical. INCLUDES the gen registry READ-ONLY (stamp at open + remap
  gen++ bookkeeping, NO consumer refusal, NO title-visible byte change; G3 reads it, A-P2-1
  resolved) and the W2p placed-declaration OBSERVATION (read-only, no gating). Tests T5/T10
  (off), T16 (read-only registry), T1/T6/T7/T8 positive controls as folds, T13 (decider fold).
  No behaviour change. BUILDABLE NOW (its findings are answered in the text). MAX reads the
  diff, then one count launch.
- Stage V1 (generation stamping + consumer refusal, ORDER 1): the backing gen registry +
  stamp InPlace/L0Dma/Placement; consumer checks (sec 3.5) refuse stale. Behind
  `VICTORY_ALLOC_GEN=1` (default off = byte-identical). Tests T1-T4, T16 counterpart (V1
  refuses). The remap paths (sec 2) bump gen. The pre-remap borrower exemption (sec 3.4).
  K1/K4/K5 fixes ride here (each behind the switch). The NEW placed-copy GPU-write declaration
  path (sec 5.2b, A-P1-2/L-P1-2) rides here or in a dedicated declaration stage: tests T12,
  T17. FIX ARM: blocked until C0 is read, this changed design is re-refuted (CONDUCTOR step 3
  repeat), and the diff is independently reviewed + MAX read.
- Stage W1 (per-allocation wait scoping, ORDER 2): the co-owned AllocRecord v1 (sec 5.2), the
  scoped wait + the one-unit read-reorder (sec 5.4). Behind `VICTORY_ALLOC_WAIT=1` (default
  off). Tests T6-T9, T11 (four-field CPU edge), T14 (one-unit split), T15 (prompt fence). Built
  ONLY if C0's CORRECTED decider (removable landing fraction + W3 decoupling, NOT card time,
  A-P1-1) says the prize is resolved and non-trivial; else PARKED at I_Lim. FIX ARM: same
  blocked-on as V1; the co-owned record must be implemented identically with the late-upload
  fix (X-1/X-2 agreed in text).
- Stage X (interaction): the remap path retires the writer entry with the gen++ (sec 7).
  Rides in V1+W1; the atomicity under the mapping lock is tested by T3 + a remap-under-wait
  test.
Each stage: independent review of the diff (not its author), MAX reads it, then a run. No
stage that holds or stores game memory runs before review.

---

## 11. In-game judgement plan (MAX, agents never launch or wait)

Spots (BOTH required for the picture goals, order 4 / A-P1-3; the former shop-only plan is
WITHDRAWN as incomplete):
- SHOP front (-2029.14, -5326.99, 5.98, 0), noon, 256 lists, save data-9376 (the canonical fps
  bar). MATCHED DRAWS (ab.py fit, gameplay camera held).
- ROAD (-2292, -5547, 3, 0), clock 12, on foot, 256 lists, save data-9376 with the stable
  road-era backup data-9376-backup-ringhost (ROAD-TEST-KIT-1: the live save oscillates between
  shop and road load points, so the road arm loads from a FRESH COPY of the backup, never the
  moving live save; the backup is never modified). The road artifact scene.
Recorder on, fresh byte copy of the exe per run, GAME-LOCK, stop when answered, mark KEEP
(eye runs autonomous, never prune). Smooth Motion off before any picture verdict (12-01).
- C0 count launch: UB=0, the PERF-LAUNCH env + ALLOC_GEN_COUNT=1 + ALLOC_WAIT_COUNT=1, two
  play phases. Answer = the two count lines (G1-G5, W1-W4) in ~3 min. Decides V1/W1.
- V1 A/B (if C0 says build): ALLOC_GEN off/on, matched draws, ms/frame at the shop. Picture
  judged by the user. Correctness: G3 stale-use refusals > 0 on a remap-heavy phase (a
  positive control in game), no new ERROR lines, card byte-exact canary PASS.
- W1 A/B (if C0 says build): ALLOC_WAIT off/on, matched draws, the settle wait ms (W1/W2)
  and frame ms. The prize is the resolved delta, NOT the whole 7-9 ms.
- HARD PICTURE GOALS (pass/fail observations at BOTH spots, every arm, not optional notes):
  - SKINNING FACES: pass = faces/skinning intact (no stale-byte skinning, the #4516 signature);
    fail = any baked-skin stale frame. Observed at the SHOP (NPCs present) and on a close face
    pass, AND at the ROAD spot (on foot). Where the scene shows no faces, state "not visible"
    explicitly (board 2880), never a silent pass.
  - RT FLICKER: pass = no ray-traced lighting/reflection flicker (rt arm); fail = any flicker
    frame. Observed at BOTH spots where RT is active; else "not visible". (Smooth Motion off
    before any picture verdict, per the 12-01 finding; the user turns it off.)
  These are the user's hard acceptance goals for any run of this work; a stage that breaks
  either goal at EITHER spot is not shipped, regardless of ms. A perf win regressing either
  goal at either spot is not a win.
- ROAD ARTIFACT NON-ATTRIBUTION (A-P1-3, consuming LATE-UPLOAD-RACE-DESIGN-1 sec 8): the road
  artifact is OPEN and UNATTRIBUTED. This design does NOT claim the wait scoping or the gen
  stamp causes or fixes it. The distinguishing observation (write-too-late vs read-too-early):
  if the artifact is a landing/upload putting OLD bytes over a NEWER write, the late-upload
  counter (late_cpu/late_gpu/would_overwrite_bytes) is NON-ZERO on the affected region at the
  artifact frame; if it is the title reusing a region before the card read it (premature done),
  the late-upload counter is ZERO there and the ladder/epoch counters (DONE_LADDER, PACE_COUNT,
  card canary) are NON-ZERO. Run BOTH counter sets and read the artifact frame's region before
  any attribution. The road save + coords now exist (ROAD-TEST-KIT-1), so it is testable; no
  release note or finding may cite the road artifact as fixed/reproduced/caused without that
  evidence. Must-fail plan gate T18 `contract_judge_both_spots`: a judgement plan carrying only
  the shop spot FAILS order 4; the counterpart carries shop AND road with both picture goals
  and the non-attribution line. (A plan-completeness gate, not a code test.)
- Limits of the judgement: one scene, one card (RTX 5080), one driver. The remap rate and
  the wait split are scene-dependent; a drive, a scene change and a load screen are owed
  before any default change. The critical path (whether the settle wait holds the title) is
  UNKNOWN (PERF-LAUNCH-1); the count's W3 title-blocked ms addresses it.

---

## 12. Limits, labelled (HARD rule)

- H_Lim: PB-13 ONLY (GPU DMA writes do not set the CPU dirty bit; MEASURED, card canary).
  The per-allocation writer record is the mechanism PB-13 forces, not a way around it. No
  new H_Lim. The card execution time of the needed writer is a hardware bound on the prize
  (the card must compute the result), but that is not an impossibility of scoping; it is the
  honest ceiling on what scoping can remove.
- I_Lim (dischargeable, implementation choices): no explicit backing generation today (Arc
  identity + address-keyed hooks); the per-submission ordered settle wait; the resource sweep
  default off; the slot-gone deferred re-dirty (gap b5); the placed-copy GPU-write declaration
  gap (gpu_writes early return 6320, sec 5.2b); the contradictory prize decider (now corrected
  to removable-only, A-P1-1); the per-copy key alternative (now withdrawn for per-backing,
  X-2); the unspecified submission split (now the one-unit read-reorder, A-P2-2); the G3
  staging (now read-only registry in C0, A-P2-1); the missing road spot (now added, A-P1-3).
  Each could be changed at a cost. None is declared impossible.
- U_Lim (OPEN, not proven): the REMOVABLE fraction of the settle wait (earlier-unrelated
  LANDING ms + multi-refresh decoupling, UNKNOWN until C0; the decider keys on this only, NOT
  card time); whether the decoupling prize is realizable within the one submission without a
  split (W3 > 1, A-P2-2); the in-game rate of the placed-copy cross-copy staleness (W2p) and
  the P9 prompt early-send hazard; whether Arc identity fully discharges pb4_gen
  (L5-CORRESPONDENCE-1 P3); the in-game remap rate under flights; whether a pure remap ever
  changes the class without bumping memclass gen (sec 3.5 finding); the critical path (whether
  the wait holds the title); the road artifact attribution (write-too-late vs read-too-early,
  needs both counter sets, sec 11).
- Nothing here is L5 (machine-checked implementation refinement). The PB-14 Verus milestone
  (L5-REFINEMENT-1) is separate; this design is CODE + MEASURED correspondence, not a proof.
  Every "KEPT" in the contract map is a design target with a named must-fail test, not a
  verified implementation.

## 13. Not checked / not claimed
- No run, no build, no cargo, no game, no network write, no subagent, no worktree edit.
- The prize fraction is UNKNOWN until C0; sec 5.6 claims at most a fraction of the landing
  part plus decoupling, never the whole 7-9 ms.
- The consumer enumeration (sec 3.5) is CODE inspection; the count stage G3 measures which
  consumers actually attempt a stale use in game (a consumer that does not check is a
  finding, and the count names it).
- The descriptor view generation and the ring epoch are precedents, not backing generations;
  the design does not reuse them as such.
- Cite corrections applied (L-P2-2): `send.rs:NNN` -> `host/send.rs:NNN` throughout (there is
  no `crates/victory-gpu/src/send.rs`); the writer-record population cite corrected from
  `writing` (6581) to the `gpu_writes` (6314) -> `defer_gpu_write` (13677) -> `declared_writes`
  (8857) -> `flight.back` chain; `card_dirty` (2296) and `card_l0_again` (8481, calls
  `card_changed_runs` at 8486) re-verified in the baseline.
- Next: CONDUCTOR step 3 REPEAT on this changed design (the refute answered here is ae2d20ee;
  a changed design is re-refuted), then the count stage C0 builds, then the fix arms per sec 14.

---

## 14. Answers to the refute (NEXT-VERSION-REFUTE-1, ae2d20ee; BUILD THE COUNT ONLY, no P0)

Every P1/P2/X-item mapped to its answer and named test. WITHDRAWN overclaims marked. The
co-owned record is sec 5.2 (SHARED-RECORD v1, identical in the late-upload design).

| Finding | Answer (where) | Named failing test | Must-pass counterpart |
|---|---|---|---|
| A-P1-1 decider contradicts honest prize | sec 6 decider REWRITTEN to removable-only (earlier-unrelated LANDING ms + W3 decoupling); card counted for attribution, NOT a trigger; former card+landing trigger WITHDRAWN | T13 `contract_alloc_decider_removable_only` (card-only fold must NOT green-light) | resolved-landing / W3>1 fold DOES green-light |
| A-P1-2 writer record blind to placed-copy GPU writes | sec 5.2 population cite CORRECTED (gpu_writes 6314 chain, writing 6581 is the wrong book); sec 5.2b NEW placed-copy declaration path; W2p counts placed writers separately; former "writing/gpu_writes 6581-6603" population WITHDRAWN | T12 `contract_pb13_placed_copy_writer_declared` (placed P write, alias B refresh ungated today) | T8 non-placed card-home writer already declared |
| A-P1-3 judgement omits road | sec 11 ROAD arm added (both spots, both picture goals, "not visible", non-attribution + distinguishing observation consumed from LATE sec 8); shop-only plan WITHDRAWN | T18 `contract_judge_both_spots` (shop-only plan fails order 4) | plan carries shop AND road |
| A-P2-1 G3 needs V1 registry | sec 6 G3 STAGING resolved: C0 builds gen registry READ-ONLY (stamp + remap gen++, no refusal, no byte change), G3 reads it; V1 adds refusal | T16 `contract_g3_readonly_registry_no_refusal` (C0 counts but does not refuse/change bytes) | T1 V1 refuses |
| A-P2-2 submission split unspecified | sec 5.4 ONE-UNIT read-reorder specified (read ready, wait not-ready own writers, re-ask, read rest, one ExecuteCommandLists, one lock); decoupling prize ~0 for measured W3=1 title-wrote case, UNKNOWN until counted; card-served route unavailable (plan_from_writers Err 11464-11466) | T14 `contract_alloc_wait_one_unit_split` (must fail on two submits / early B read / dropped re-ask) | one-unit reorder passes |
| A-P2-3 same-copy exclusion under per-backing key | sec 5.2 per-BACKING key mandated; same-copy exclusion preserved as per-refresh FILTER (under_others 5340/5360-5374); "or shadow id + gen" WITHDRAWN | T17 `contract_pb01_per_backing_key_unifies_aliases` (per-copy key misses cross-copy; dropped exclusion over-waits) | per-backing key + filter passes both legs |
| A-P2-4 count ON overhead | sec 6 COUNT-ONLY SAFETY: byte-identical is about BYTES not timing; registry reads add CPU overhead ON, UNKNOWN, stated; no perf win claimed from count arm | (stated, not a code test; mirrors LATE sec 10) | off = byte-identical T5/T10 |
| X-1 consumed record lacks CPU edge | sec 5.2 FOUR-FIELD AllocRecord v1 {generation, last_writer_flight, writer_fence, writer_landing}; three-field consumed record WITHDRAWN; writer_range folded into declaration+key+filter | T11 `contract_pb07_four_field_cpu_edge` (three-field waiter proceeds after fence before landing) | four-field holds until CPU edge; card-served proceeds at fence |
| X-2 per-copy key would not unify aliases | sec 5.2 per-backing (section,gen,offset) key MANDATED; per-copy alternative WITHDRAWN | T17 (two copies aliasing one backing) | per-backing unifies |
| X-3 invalidation agreement | CONFIRMED CORRECT by refute, KEPT unchanged (sec 5.2 / sec 7): remap retires writer entry atomically with gen++ under mapping lock; pre-remap borrower keeps old backing to fence | T3 `contract_pb08_borrower_keeps_backing` (existing) | new lookup sees new gen |
| X-4 interim vs final handoff | sec 5.2 / sec 5.2b: interim covers NON-PLACED CARD-HOME only; placed declaration + per-backing key are the final; LATE sec 5 states the migration | T12 + T17 (final covers placed + aliases) | interim T8 covers non-placed |
| L-P1-2 (shared) placed blind spot | same as A-P1-2; the LATE interim (ii) inherits it and says so | T12 | T8 |
| L-P2-1 prompt early-send (shared) | sec 5.3 FenceRef carries fence_id (submission OR prompt gear fence); T15; LATE sec 2 P9 enumerates the path | T15 `contract_p9_prompt_fence_ordering` (FINISHED-only waiter proceeds before prompt copy) | submission-fence writer resolves on FINISHED |
| L-P2-2 cite corrections | sec 13: host/send.rs prefix, gpu_writes chain, card_dirty/card_l0_again re-verified | (documentation precision) | mechanism confirmed present |

WITHDRAWN overclaims (explicit, not silent):
1. sec 6 decider "W2 earlier-unrelated card + landing ... build the scoped wait" -> removable
   landing fraction + W3 decoupling ONLY (card is non-removable, sec 5.6, queue order PB-8).
2. sec 5.2 population "Shadow::writing/gpu_writes -> pending/flights.declare, 6581-6603" ->
   the gpu_writes (6314) declaration chain; writing (6581) is the refresh-side book; NEITHER
   populates placed-copy GPU writes (new path sec 5.2b).
3. sec 5.2 key "or by shadow id + gen" -> per-backing (section,gen,offset) mandated; per-copy
   is insufficient for cross-copy ordering.
4. sec 11 shop-only picture plan -> shop AND road (order 4).
5. the three-field consumed AllocRecord (in the late-upload design) -> four-field v1.

KEPT (the refute could NOT break these, unchanged): the honest-prize framing (sec 5.6: scoping
does not make the card finish sooner; prize at most a fraction of the 0.3 ms landing plus
decoupling, UNKNOWN until counted, never the whole 7-9 ms); the REFUSE/REBASE direction and
three-authority decomposition (consumed from LATE); PB-13 routing (declaration I_Lim
bookkeeping, watch floor the only H_Lim); generation-invalidation + pre-remap-borrower (sec
3.4/7); Arc-identity analysis (fresh lookups only, sec 3.6); remap R1-R10 enumeration
(protection/commit/coalesce correctly do NOT bump gen); the missing-heap b5 staleness + K4 fix;
the count-only-first staging and off = byte-identical discipline.

BUILDABILITY:
- C0 (count stage): BUILDABLE NOW. Its findings (A-P1-1 decider, A-P2-1 G3 staging, A-P2-4
  overhead, W2p placed observation, road arm for the later judgement) are answered in the text.
  It is genuinely count-only (read-only registry, no refusal, no title-visible byte change).
- V1 / W1 (fix arms): the P1s are now answered in the TEXT, so the text gate is cleared, but
  they remain BLOCKED on: (a) C0 being read (the corrected removable-only decider decides W1;
  G3/V1 readiness decides V1), (b) a RE-REFUTE of this changed design (CONDUCTOR step 3 repeat),
  (c) the co-owned AllocRecord v1 + per-backing key + placed-copy declaration implemented
  identically with the late-upload fix, (d) independent review of the built diff + MAX read
  before any run. W1 specifically only if the removable prize is resolved and non-trivial;
  else PARKED at I_Lim (the card execution ceiling, not an impossibility).

WHAT REMAINS UNKNOWN: the removable landing fraction + decoupling prize (until C0); the
in-game placed-copy cross-copy staleness rate (W2p) and P9 prompt hazard rate; whether Arc
identity fully discharges pb4_gen; the critical path (does the settle wait hold the title);
the road artifact attribution; whether the picture goals are produced by this race (candidate,
the judgement plan decides). Nothing here is L5; every KEPT is a design target with a named
must-fail, not a verified implementation. PB-13 stays the only H_Lim.