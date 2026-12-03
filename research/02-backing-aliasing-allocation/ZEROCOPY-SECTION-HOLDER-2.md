# ZEROCOPY-SECTION-HOLDER-2: one home per physical backing (revision, 2026-12-02)

Design only. No code, no build, no run, no commit, no post, no subagent.

This revises `ZEROCOPY-SECTION-HOLDER.md` (option B, one holder per physical page) to answer every open P0 of its
independent REFUTE (verdict BUILD WITH CHANGES, only S0 count may be built) and to adopt the physical-backing identity
model that native evidence confirms. The user confirmed the direction ("yup its that one home", WORKBOARD 04:4x).

Labels: **KIT** (the console contract, by rule id from `W\docs\contracts\` and our gdkx-findings ids, kit GDKX
10.0.26100.9661, our words), **MEASURED** (our run, our card test, or our code as read), **CODE** (read in the current
tree, file:line below), **THEIRS** (procotos-art / upstream, relayed, not verified by us), **DESIGN** (the proposal),
**GUESS** (unproven). A SILENT rule is not a licence: it is counted or measured, and a title-visible change there needs
the user's sign-off.

**Base tree (CODE).** `W\build-substrate-wire`, branch `max/substrate-wire`, head **5e81405fd** (P1-A fix), off
`max/fox-all` 4030004c9. Every line number below was read or located in THIS tree. The old design's lines were
`build-ondemand` (max/ondemand e5f94b442 / bae0aa673); that tree is a different, older line. **The land-on-demand port
(`ondemand.rs`) is NOT in the current tree** (CODE: no `ondemand.rs`, no `ondemand/` dir). Section 2.8 and stage S0a
say what that means for the build. The substrate (`watch/lowprivate.rs`, `xmem/lowprivate.rs`) and the L0/WC_BAR
consumers ARE here (SUBSTRATE-WIRE-1, FOX-ZEROCOPY-1).

Kit graph used: `graphify-kit` query on XMemMapPhysicalPages / XMemGetWriteWatch / physical-page allocation (the pages
behind MEM-A12/A14/A16, MEM-7). Code graph used: `graphify-code` query on lookup_with / BUFFERS / LOOSE / others_hold /
beside / private_whole / place_part (snapshot src-current, stale for fox-all; every line re-read in the worktree).
Notes graph used: `graphify-notes` query on the section-holder topic. Anchors: `docs/anchors/CODEBASE_MAP.md`,
`LOCK_ORDER.md`. **Exa MCP is not connected in this session** (no exa tool present); the driver/D3D12 facts below are
the tree's own MEASURED header (`inplace.rs:9-36`) and card tests, not Exa. Where a driver question is open it is named
in section 10, not guessed.

---

## 0. The answer in short

1. **The identity model is adopted.** One home per PHYSICAL BACKING, not per user-visible address and not per mapping.
   The backing of a section page is `(section handle, byte offset)`; the backing of a private allocation is
   `(allocation base, offset)`. Six things are separated (section 1): guest allocation identity, physical backing, view
   aliases, mapping epoch, resource/view generation, last fence per backing. The current tree ALREADY holds the
   backing-to-aliases table (`inplace::Views.pages`, CODE 368) and the contiguous-run resolver (`xmem::runs`, CODE
   1173); the holder adds the owner, epoch, generation and last-fence record around them.
2. **This removes the alias-fallback storm.** The substrate's eligibility gate asks "is this MAPPING private and
   unaliased?" A page shown at 3-60 addresses answers no, so every such mapping falls back to per-address views and L0
   opens 0 heaps (MEASURED, live log 03:3x, HAND-NICK-ZEROCOPY). The backing model asks "what is the BACKING and who
   owns it?" The backing exists regardless of alias count; the heap opens on the backing run once; aliases are views
   tracked against the owner. No per-address fallback (section 1.3).
3. **Every P0 is answered in the text with a named must-fail test and a positive control** (section 3). P0-1
   DirectStorage pre-write landing by backing; P0-2 in-flight-by-backing over live AND released copies plus fence-ordered
   landing; P0-3 the ahead note at every alias when a held writer completes; P0-4 backing-keyed notes told before the
   reader's asking, use hook before `nothing_new`; P0-5 the engine re-derived on the current tree with the mapping lock,
   same-buffer refusal and declared-range pend; P0-6 the owner took the WHOLE block (`Shadow::landed`, CODE 8025).
4. **The heap opens on contiguous backing runs** (section 5), reconciled with the three measured D3D12 routes and the
   SEC_RESERVE pool. Option D (tile mappings into an opened heap) is DEAD on this driver: tile mappings into such a heap
   are refused and REMOVE THE DEVICE (MEASURED, `inplace.rs:31-32`).
5. **Level-based build kept, count first.** S0 (count) is buildable on the current tree now, with the refute's P1-1
   changes. Nothing is held at any level until the bars R1-R10 are met and an independent re-refute passes (section 8).
6. **It does not fix the stretch at 256 by itself** (section 9): the private write-combined allocation is a different
   backing class, covered by the substrate/in-place route, not by the section holder.

---

## 1. The identity model (THEIRS, adopted; mapped to our tree)

THEIRS (procotos-art, relayed by the user, WORKBOARD 04:3x; label THEIRS until we verify): native did NOT treat
"private whole range" as the resource identity. It separated six things and opened the heap on contiguous physical
backing runs (anonymous and shared-memfd 64 KiB host imports), evolving from per-page imports to runs. It kept the
physical-page owner and reservation SEPARATE from the user-visible range, so aliases do not force a fallback to
per-address copies. The "last fence per physical backing" is the synchronization that makes direct GPU access to aliased
memory safe. We asked for the epoch/generation/fence/run patch specifics on foxhound#413 (issuecomment-7333120138);
they are not in hand yet (section 10).

### 1.1 The six identities, and where each lives here

| # | Identity | THEIRS | Our tree today (CODE) | What the holder adds (DESIGN) |
|---|---|---|---|---|
| (a) | Guest allocation identity | the user-visible range | `xmem` reservations / `track_virtual`; `allocclass`, `memclass` records; `shadow::BUFFERS` keyed `(start, resource)` (9191), `register(resource, start, len, allow_uav)` (9259) | nothing new; the guest range is NOT the holder key |
| (b) | Physical backing | the actual pages | section page = `(section, offset)` in `Views.pages` (368); private = `(alloc base, offset)`; `xmem::runs` (1173) groups consecutive pages of one allocation into contiguous runs; `Views.sections` records `(handle, bytes, committed)` (372) | the **backing record** keyed by (b), one per 64 KiB page (or per run), holding owner + state + fences |
| (c) | View aliases | one page at many addresses | `Views.pages[(section,offset)] -> Vec<address>` (368); `pages_of` (535), `shown_elsewhere` (512), `views_of_section` (550), `has_alias` (493) | aliases tracked against the backing's owner; a new alias joins the record, never forces a copy fallback |
| (d) | Mapping epoch | invalidates stale views on remap | the journal has asking-number epochs (`epochs.rs`, `note_landed` 3882) but NO per-backing mapping epoch; `BUFFERS_CHANGED` (9201) is a global copy-table version | a **per-backing epoch**, bumped when `Views.pages` for the backing changes (map/unmap/remap); a cached GPU view or card-copy plan carries the epoch it was made at and is re-derived when stale |
| (e) | Resource/view generation | invalidates on new resource/alias | `register` keys `(start, resource)`; a released buffer leaves the tables (resource.rs, shadow.rs `others_hold` 9291) with no generation | a **generation per guest resource and per copy**; the owner reference carries `(resource, generation)`; a released copy's generation retires but its in-flight writes still count against the backing until landed (P0-2) |
| (f) | Last fence per backing | the sync for direct GPU access to aliased memory | the port had `newest` per block (ondemand, absent here); `host::landed_ticket` / flights exist; no per-backing fence | **`backing.newest`** = newest fence of any submission that declared a write to this backing through ANY copy/alias, live or released; **`backing.settled`** = newest fence whose bytes are in title memory or in the owner's card buffer. Governs authority and read-through (1.4) |

### 1.2 The backing record (DESIGN)

Key: `(section, offset)` for view memory; `(alloc_base, offset)` for private. One record per 64 KiB backing page; a
contiguous run of pages of one allocation may share a record (the run is what the heap opens on, section 5). Fields:

- `owner: Option<(copy id, resource, generation)>`, the one copy whose card buffer holds the truth.
- `aliases: Vec<address>`, mirrored from `Views.pages`; every title address showing the page.
- `epoch: u64`, mapping epoch (d).
- `newest: u64`, `settled: u64`, last fences (f).
- `in_flight: set of (copy id, generation, fence, declared range)`, every declared writer not yet landed, LIVE OR
  RELEASED (P0-2). A released copy is removed from `BUFFERS`/`LOOSE` but its entry stays here until its flight lands.
- `kernel_gate: bool`, a DirectStorage/kernel write to this backing is in progress (P0-1); closing is barred while set.
- `state: Free | Held | Demoted | Late`, the port's bits, re-keyed by backing.
- `version: u64`, bumped on every owner hand-over / landing, for the ahead note (P0-3) and stale-view checks.

Lock: one mutex per record (or a sharded table). Order: the record lock is taken UNDER the views' lock (`VIEWS`) and
ABOVE the guards' stripe, per `docs/anchors/LOCK_ORDER.md`. **The independent review must verify no cycle** with the
mapping, guard and pending/flight locks (the handoff's open lock question, MAX-MORNING item 7). No record lock is held
across a `VirtualProtect`, a fence wait, or a kernel call (MAX-HOLDER-2: a 4.24 s freeze was `VirtualProtect` under the
guards' lock; the holder must not repeat it).

### 1.3 How this removes the alias-fallback storm

The storm (MEASURED + CODE, HAND-NICK-ZEROCOPY, live log 03:3x):

1. The substrate makes a mapping private only if no page is shown at any other address (`xmem/lowprivate::make`, the
   AL-1/AL-3 rule). The big card copies map SECTION pages shown at 3-60+ addresses, not the 32-bit graphics reservation.
2. So those pages are never private; they stay section views. `inplace::private_whole` (732) requires
   `MEM_PRIVATE + MEM_COMMIT + PAGE_READWRITE + one region`; a guarded section view fails it.
3. `try_open_low_l0_dma` (1074) -> `place_part` (120) -> `private_whole` refuses -> L0 opens 0 heaps. WC_BAR needs a
   registered write-combined region; the section pages are not one -> 0 placed. The substrate pays ~4.5 ms/frame asking
   ~3.9 GB walked for zero DMA benefit (MEASURED).
4. Every alias of a private page forces `back()` to views (bytes copied out, run read-only for the moment). At 3-60
   addresses that is a fallback per mapping, the storm.

The backing model (DESIGN):

1. The holder key is the BACKING `(section, offset)`, which exists whether the page is shown at 1 address or 60. The
   owner is one copy; the other 59 addresses are aliases in `Views.pages`, tracked against the owner. No alias makes the
   backing "not private"; the backing is a section, and that is fine.
2. The heap (for the upload/store sides, section 5) opens on the backing RUN once, via the section route, not on a
   per-address private allocation. A file-mapping heap is the section itself: views may be unmapped, remapped or
   protected with the heap alive (MEASURED, `inplace.rs:22-27`). Aliases never constrain it.
3. Title CPU writes on section pages are tracked by the GUARDS' clean bit (`published`, 2629; `block_published`, 3935),
   not by a `GetWriteWatch` walk. Section views are never kernel write-watched (the guard path; `ask_run` 1533 asks the
   kernel only for non-view memory). So the section class pays NO asking walk. The kernel write-watch stays for the
   private substrate class (single-address runs, where it is cheap and correct).
4. GPU writes are tracked by the per-backing last fence (f), not by the kernel watch (a card DMA write names 0 pages,
   MEASURED card test MAX-LOWPRIVATE-1 s4b). Landings are declared to the backing record.

Net: the eligibility gate points at the BACKING CLASS, not the mapping class. The section pages become eligible for one
home; the private reservation keeps its own substrate. The two are complementary, not competing. The storm is gone
because there is no per-address private requirement to fall back from.

### 1.4 What the last fence governs (DESIGN, THEIRS's sync)

- **Owner authority.** The owner's card buffer is authoritative for the backing's declared-written bytes as of
  `backing.newest` once every writer `<= newest` has completed on the card. `backing.settled` advances as writers land
  (into title memory) or are held closed with a slot that will land on touch. While `newest > settled` and a writer is in
  flight, the backing is NOT holdable (P0-2) and a read through another alias must take the eager path or wait.
- **Read through another alias.** A submission that reads the backing through alias B (not the owner) may do so only
  after B's card copy is current as of `backing.newest`: level 2 lands first (or refuses), level 3 copies owner->B on the
  card in the submission's prelude, queued behind every earlier submission so the owner's writers have run. The copy is
  refused (`NotOnCard`) -> level 2's landing. This is I5 (current before use), now keyed by backing.
- **Title memory authority.** For bytes the title wrote after the owner's last take, title memory is authoritative; the
  guards' journal notes them and the owner's refresh takes them. A landing merges only what the card changed
  (`safecopy::merge`, title wins, LD-A1/A16). The last fence does not override a title write made after submit (CP-A25).

---

## 2. The facts, re-read in the current tree (CODE)

### 2.1 Copies are keyed by address; the backing tables already exist

- `BUFFERS: RwLock<BTreeMap<(u64 start, usize resource), Entry>>` (shadow.rs:9191); `LOOSE: RwLock<BTreeMap<(u64 start,
  u64 len), Arc<Shadow>>>` (9913), 4 MiB windows. `lookup_with` (9408) walks back from the address. `register` (9259).
  No key holds a section or offset. Two title buffers over two addresses of one page are two copies (unchanged from -1).
- `others_hold(id, start, end)` (9291) scans the entries below (the 256-entry limit, P1-7). `spans` (9344).
- **Backing tables (the identity model's (b)/(c) are already here):** `inplace::Views.pages: BTreeMap<(usize section,
  u64 offset), Vec<usize address>>` (368); `Views.views: BTreeMap<address, (len, section, offset)>` (363);
  `Views.sections: Vec<(handle, bytes, committed)>` (372, `committed` = "only such a section can be opened as a heap",
  `title_memory_section` 405). `pages_of(page)` (535), `shown_elsewhere` (512, 2..=MANY_VIEWS), `views_of_section(section,
  offset, len)` (550), `has_alias` (493), `any_view` (484). `title_memory_view` (432) fills, `views_gone` (452) empties.
- `xmem::runs(pages, offset, len)` (1173) resolves physical page numbers to contiguous `(Slice{section, index}, n)` runs
  of ONE allocation (test `runs_group_consecutive_pages_of_one_allocation` 3630). This is THEIRS's run model, already
  present for DirectStorage. `xmem::shown_at(pages, offset, len)` (1320) gives the address runs a backing write lands at.
- The old design's `section_page` / `beside_page_all` symbols are NOT in this tree; the equivalents are `pages_of` +
  `Views.pages` and `beside_page` (703, still `[usize; 8]`, returns None above 8 addresses). `beside` (667) is our own
  unguarded whole-section view.

### 2.2 Landing and notes (the P0-2/P0-3/P0-4 surface)

- `land::Notes` (586): `pages` (4 KiB), `spans`, `landed: Vec<(block, *const Shadow, ahead)>`. **`Notes::ahead` (636)
  EXISTS** in the current tree: it notes a span left ahead in a lazy copy as written, so textures, descriptors and other
  copies take it again and fault it in, and notes the copy up to date via `landed_ahead`. This is the answer P0-3 asks
  for; the port dropped it, the current tree has it.
- `Notes::flush` (649) -> `watch::landed_beside(pages, spans)` (3843). `landed_beside` notes LANDED per 4 KiB page and,
  via `elsewhere(at, len)` (1522), at every OTHER ADDRESS of the page; then `note_landed` (3882) and
  `descriptor::host::remapped` at each address and each other address (3871-3875).
- **`elsewhere` (1522) is ADDRESS-keyed**: `shown_elsewhere(at/BLOCK*BLOCK, at+len)`, gated on `view_guard()`. So if the
  owner's address is remapped before the flush, `elsewhere` at the old address finds nothing and the page's other
  addresses are never told (P0-4's deterministic variant, confirmed in this tree).
- `land::piece_at` (704) merges through `inplace::beside(title, end)` (our side view) when `beside_on()` (60); it calls
  `watch::landing` (3805) for the differing pages when NOT beside. **No holder/touching check** (the port added one;
  absent here). So a relay landing writes a held backing with no land-first (P0-2, confirmed).
- `Shadow::landed(block, before, now)` (8025): `held = copied.pages[page] != 0 && >= before && block_published(block)`.
  `copied.pages` is per 4 KiB page; a page only partly in the refreshed range is copied in part and NOT noted (the P0-6
  hole). `Shadow::landed_ahead` (8055) is the lazy form (no published bit; lazy copies are write-watched private only).
- `watch::landing` (3805) notes LANDED + `elsewhere` + `writing`. `watch::block_published` (3935), `written_since_taken`
  (3954), `landed_lately` (3941).

### 2.3 Guards, kernel writes, DirectStorage (the P0-1/P1-3 surface)

- `watch::kernel_writing(at, len)` (6102): `lazy::land_range(Who::KernelFile)`, takes guards, `open`, pushes the
  `(first,last)` range into `g.kernel` (6121), `settled` + `wait_opening` (6126-6128). The `g.kernel` mark is the existing
  "no asking makes this read-only while the kernel writes" mechanism (P1-3's range mark exists; the holder's arm must
  test it under the stripe).
- `watch::put_beside` (2218), `published` (2629), `cover` (4806), `protect_alias` (4838), `open` (4977), `guard` (4098),
  `MANY_VIEWS = 64` (4786), `writes_with` (1590), `ask_once` (1193), `kernel_written` (679) / `kernel_written_in` (695),
  `came_back` (6417). `view_guard()` gates `elsewhere`; with `VICTORY_VIEW_GUARD=0` no other address is read-only (P1-4).
- **DirectStorage (P0-1), current tree:** `dstorage::into_pages` (2405): `xmem::page_window(pages, offset, len)` (2413)
  -> fill -> `drop(window)` (2417) -> `xmem::pages_written` (2418). Buffered path: `write_physical` (2431/2436) ->
  `pages_written` (2439). `xmem::page_window` (1291) returns a `PageWindow` holding a `lowprivate::Gate` (shared, so no
  mapping is made private under it); `write_physical` (1224) takes the same gate and fills through `Section::window`
  (667, the kept whole-section view, commits pages on demand). **`pages_written` (1361) runs AFTER the fill**: it calls
  `shown_at` then `kernel_will_write` (stream_notice) or `title_memory_written` per address run. So the notice is after
  the new bytes are in; a holder that lands on the notice puts the card's older bytes over them (P0-1, confirmed).
- `xmem::Section` (643): `handle`, `pages`, `flags`, `window: OnceLock<usize>` (the kept view), `committed` bit per page.
  Section creation (1024-1031): `PAGE_READWRITE | if on_wine() { SEC_COMMIT } else { SEC_RESERVE }`. **The pool is
  SEC_RESERVE on Windows** (section 5).

### 2.4 The refresh drop sites (P0-4) and the card-copy path

- `nothing_new` drops a refresh in the CALLERS, not in `update`: host.rs 14900, 14907, 14925, 15106, 15414, 15481,
  15642 (CODE). Title memory unchanged at X2 -> `nothing_new` true -> `update` (6813) not called -> nothing lands, no
  card copy planned. The use hook must sit BEFORE these (P0-4).
- `plan_from_writers` (host.rs:11217), `VICTORY_REFRESH_FROM_WRITERS` (5397-5421, off by default), `under_others` (5281).
  The level-3 card copy reuses this pair list, given source and destination offsets by BACKING (not address).
- `copy_mapped` (15679), `write_mapped` (15926) are the page-mapping-copy paths (MEM-A22); they call `touching` in the
  port, absent here. `host::read` (the texture pass) is the by-notice reader P0-3 names.

### 2.5 The L0 / WC_BAR consumers and the substrate (CODE)

- `try_open_low_l0_dma(start, len, allow_uav)` (1074) -> `place_part` (120) -> `private_whole` (732) -> `open(From::Part)`
  -> `OpenExistingHeapFromAddress1`. `card_l0_dma_allows` (7459) gates `!gone, !allow_uav, !changes_only, !send_changed,
  !written, bounds`. `l0_dma_let_go` (1142) marks gone, waits `host::landed_ticket`, drops the heaps before `back()`
  protects/releases (error 87). `wc_bar_wants` (1247) needs a registered WC region and `!allow_uav`.
- The substrate: `xmem/lowprivate.rs` (make/back/gate/write), `watch/lowprivate.rs` (asking by run, LANDED count).
  `VICTORY_LOW_PRIVATE_WATCH` launch-only, default 0. Its eligibility is per-mapping private + unaliased (the storm).

### 2.6 The in-place opening machinery (CODE, the section-5 base)

- `From` (215): `Region(base)` = whole VirtualAlloc allocation; `Part(at, bytes)` = committed part; `Section(handle)` =
  SEC_COMMIT section. `open` (225) dispatches: Region -> `OpenExistingHeapFromAddress`; Part ->
  `OpenExistingHeapFromAddress1` (ID3D12Device13); Section -> `open_section(device, handle, section_by_view())`.
- `open_section` (273): if `by_view`, `MapViewOfFile(section, FILE_MAP_ALL_ACCESS, 0,0,0)` then
  `OpenExistingHeapFromAddress(view)`; else `OpenExistingHeapFromFileMapping(handle)`. `section_by_view()` (255) default
  ON. **MEASURED reason (247-250):** on RTX 5080 driver 616.56 a heap on the section ITSELF left 239 MB system commit
  after the process ended; one on a VIEW left none (`section_heap_commit_after_the_process_ends` probe). A view above
  4 GiB or reserved pages is refused E_INVALIDARG (297-298).
- `place` (348): `CreatePlacedResource` with `ALLOW_CROSS_ADAPTER | ALLOW_UNORDERED_ACCESS`, row-major buffer.
  `place_for` (136) turns down view memory (`cover != None`, 141) and over-budget; `title_memory_freeing` (183) lets go
  before the title's free; `section_view_gone` (320) unmaps the heap's view after flights (`host::retire`).
- **Only the probe opens a section heap today** (252-254): the pool is SEC_RESERVE, which no heap takes.

### 2.7 The lazy engine is NOT the section holder (CODE)

`lazy.rs`: `LAZY_LAND` launch var (99), `Slot` (155), `slot_for` (332), `land` (487), `land_ahead` (652), `land_range`
(703), `on_fault` (935). `landed_ahead`'s comment (8048-8054): "lazy copies are of write-watched private memory, never
guarded." So lazy is per-copy, private-class, write-watched. It is NOT a per-backing holder for guarded section pages.
The holder engine must be built (S0a), reusing the current tree's primitives (Views.pages, guards, beside, Notes,
safecopy::merge, the fault-handler shape), with the port (bae0aa673) as the reference mechanism and H's fixes required.

### 2.8 The base decision (DESIGN)

The refute said "base H" (bae0aa673, max/ondemand). H is on the release line, a month behind the user's live
fox-all/substrate-wire line, and `ondemand.rs` is absent here. **The revision bases on the current tree
(build-substrate-wire 5e81405fd)** because (a) the brief says re-read here, (b) the substrate + L0 consumers are here,
(c) the release line is stale. The holding stages re-derive the port's engine as a new `holder.rs` (S0a), exactly as
substrate-wire re-derived lowprivate (12 files, 1751 ins). Every "port, as is" row of -1 is re-read against the current
tree's equivalent or noted absent (2.1-2.7). S0 (count) needs NO engine: it evaluates the eligibility predicate over the
existing tables and probes by it.

---

## 3. Answers to P0-1 .. P0-6 (each: sequence, fix, named must-fail test, positive control)

A test "must fail if the answer were wrong": each names the mutation that makes it go red (the positive control). Tests
live in `holder/tests.rs` (new) unless said; card tests are `#[ignore]`, run when no game is up.

### P0-1. DirectStorage writes physical pages under a held page; the landing it triggers puts older card bytes over them

**Sequence (CODE, current tree).** S_n writes backing P through owner A; P held; no CPU touch. The title waits S_n's
fence and reuses the pages: a DirectStorage request naming P's page numbers. `into_pages` (2405) -> `page_window` (1291)
fills P through `Section::window` (667) -> `drop(window)` -> `pages_written` (1361) -> `shown_at` -> `kernel_will_write`
/ `title_memory_written` AFTER the fill. A holder that lands on that notice reads the owner's card bytes (S_n's, older
than the stream) and merges them over the new data at every address. The title is told the request is done and reads
S_n's bytes inside the new data, for good. KIT V11 (ZEROCOPY-KIT-MINE-2): a request may name physical page numbers; the
hardware writes by physical address, no CPU address faults. Eager mode is right (S_n landed before its fence); this is
new with the holder.

**Fix (DESIGN, identity model).** Land by BACKING before the fill, and bar closing until the fill is told:
1. A new hook `holder::kernel_will_write_pages(pages, offset, len)` called at the TOP of `page_window` (1291) and
   `write_physical` (1224), BEFORE any byte is written, under the same `lowprivate::Gate` the window already holds. It
   resolves the backing runs (`xmem::runs` 1173), and for each held backing: lands it (read the owner's card bytes back
   through `beside`, merge into the section), demotes it, and sets `backing.kernel_gate = true`.
2. While `kernel_gate` is set, `arm` refuses to close that backing (the closing bar). The gate is cleared in
   `pages_written` (1361) AFTER the notice, so the title's new bytes stand and the journal notes them at every alias.
3. The notice itself becomes backing-keyed (P0-4): `pages_written` tells the backing record, which notes every alias,
   not `elsewhere` at one address.
4. The probe in count mode (S0) uses the same pre-write hook, so P0-1 applies to the probe too (refute P1-1).

**Named test (must fail).** `holder::tests::a_directstorage_write_to_a_held_backing_keeps_the_new_bytes_at_every_alias`:
hold a backing at 3 aliases; run a DirectStorage-style fill by page number through `page_window`; assert the NEW bytes
at all 3 addresses and that the owner's older card bytes are not merged over them.
**Positive control:** remove the pre-fill `kernel_will_write_pages` landing (land on `pages_written` instead, as today);
the test goes red (the card's older bytes appear inside the new data). A second control: drop the `kernel_gate` closing
bar and arm during the fill; the fill's write fails on a no-access page (the test asserts the fill succeeded).

### P0-2. A released copy's in-flight writes are unseen; the owner's copy stays without them; land-first inverts two landings

**Sequence (CODE).** The hold rule asks the owner's pending ranges and the copies in the tables now. The title's Release
of a buffer removes it from `BUFFERS`/`LOOSE` with no wait for its flights; its copy lives on and its landing still comes.
Nothing in `land::piece_at` (704) lands a held backing first (no touching check, 2.2). At 256 ahead: S1 (fence 101)
writes P through B at X2, eager; the title releases B; S2 (fence 102) writes P through A at X1, refreshed before S1
landed; P held. S1 lands under the held backing; `landed_beside` notes X1; A's refresh leaves the block alone while held;
S3, S4 through A read pre-S1 bytes wherever S2 did not write. With a land-first stop rule, the landing thread lands A's
block (waits 102) then S1's piece goes over it: the title, told of 102, reads S1's value. Silent.

**Fix (DESIGN, identity model (e)/(f)).** Key "in the air" by BACKING over ALL copies, live and released:
1. `backing.in_flight` holds `(copy id, generation, fence, declared range)` for every declared writer not yet landed. A
   released copy's entry STAYS until its flight lands (the generation retires in `BUFFERS` but not here). The hold is
   refused while `in_flight` is non-empty for the backing (any address, any copy).
2. `backing.newest` = max fence in `in_flight` plus the owner's declared writers. The hold requires `newest == settled`
   (no writer in the air) at the arm, rechecked under the mapping lock (P0-5).
3. A landing piece that meets a held backing is ordered by FENCE, not land-first: `piece_at` compares the piece's fence
   with `backing.settled` and the holder's newest. An older piece never lands over a newer one; if the piece is older than
   the held owner's settled bytes, it is merged only into the bytes it wrote (safecopy::merge, title wins) and the owner
   is re-noted; if newer, the holder lands first or the piece waits for the owner's writer. The stop rule reports the
   meeting BEFORE the damage, and the fence order prevents the inversion.
4. The relay landing path (`piece_at`) gains the backing check; `copy_mapped`/`write_mapped` (15679/15926) keep their
   `touching` equivalent by backing.

**Named tests (must fail).**
- `holder::tests::a_released_copys_flight_at_another_alias_refuses_the_hold`: S1 through B at X2 in flight, release B,
  try to hold P through A at X1; assert refused (`in_flight` non-empty). **Control:** drop released copies from
  `in_flight` at Release; the hold passes and the test goes red.
- `holder::tests::an_older_piece_never_lands_over_a_newer_held_one`: two flights, fences 101 and 102, both write P;
  land 102 first (held), then attempt 101; assert the title reads 102's bytes where both wrote. **Control:** replace the
  fence order with unconditional land-first; 101 ends on top and the test goes red.

### P0-3. While held, nothing tells the by-notice readers; a placed texture over the page keeps old texels with no bound

**Sequence (CODE).** What makes a placed texture due is a notice: `descriptor::host::remapped` (from `landed_beside`
3871), `guard_told`, `page_written`, `streamed`, descriptor writes. A held backing whose writer completes gives none of
these in the port. The idle sweep takes blocks not written for 600 frames; a block written every frame never qualifies.
S_m samples a texture over P: the host texture from before S_n. KIT V7/LD-A1: S_m reads S_n's bytes. THEIRS's dark indoor
shadow spots fit this class (GUESS).

**Fix (DESIGN, identity model (c)/(f)).** Give the ahead note at EVERY alias when a held writer completes, and note the
owner up to date. The current tree HAS the mechanism: `Notes::ahead` (636) + `Shadow::landed_ahead` (8055).
1. When a held backing's writer flight completes (its fence reaches `settled`), the holder emits `Notes::ahead` for the
   backing's declared spans, keyed by BACKING so the note reaches every alias in `Views.pages`, not just the owner's
   address. `landed_beside`'s `elsewhere` is replaced by a backing-keyed enumeration (`views_of_section` 550) for held
   backings (P0-4).
2. The owner is noted up to date via `landed_ahead` (it holds exactly the card's bytes); other copies and textures take
   the block again and fault it in (or get the level-3 card copy).
3. Alternatively (the conservative bar): refuse to hold a backing with a placed texture slot (`placed.slots_in`) or read
   by the by-address arena (`memory.rs`), counted in R4. The note is the preferred fix; the refusal is the fallback if
   the arena's readers cannot all be traced (refute "not checked": memory.rs).

**Named test (must fail).** `holder::tests::a_texture_at_a_second_alias_of_a_held_backing_shows_the_new_bytes`: hold P
through A at X1; a placed texture lies over P at X2; S_n writes P; after S_n's fence, sample the texture; assert the new
texels. **Control:** suppress the ahead note for held backings (the port's behaviour); the texture keeps old texels and
the test goes red. A second control: note only the owner's address (address-keyed `elsewhere`); X2's texture is never
told and the test goes red.

### P0-4. Another copy's use is unseen by the hook; level 2's land-then-refresh gives old bytes in that submission; a remap loses the note

**Sequence (CODE).** (a) The landing's note is queued and told by `tend` at the start of the NEXT submission; B's refresh
now asks the journal, X2 is guarded and not noted, takes nothing; S_k's draw through B reads old bytes. (b) Deterministic:
the title remaps the owner's address X1; `mapping_changed` lands P and notes X1; X1 then shows Q; `landed_beside(X1)`'s
`elsewhere` (1522) looks up Q's addresses, so P's X2 is never told; every by-notice reader of P stays old for good.
(c) The hook at the head of `update` is never reached: `nothing_new` drops the refresh in the callers (host.rs 14900,
14907, 14925, 15106, 15414, 15481, 15642); title memory unchanged at X2 -> no `update` -> no land, no card copy.

**Fix (DESIGN, identity model (c)/(d)).**
1. **Backing-keyed notes.** `Notes` carries `(section, offset)` alongside the address; `landed_beside` / the holder's
   note enumerate aliases via `views_of_section` (550) / `Views.pages`, NOT `elsewhere` at the owner's address. A remap
   of the owner's address bumps `backing.epoch` but the backing record survives; the note still reaches X2..Xn. The
   late list and demotion are keyed by backing too (P1-6).
2. **Tell before the reader's asking.** The holder's note is given when the writer completes, before B's next asking;
   B's refresh sees the journal note at X2 and takes the block (or gets the card copy). No reliance on `tend` at the next
   submission's start.
3. **Use hook before `nothing_new`.** The hook that detects "another copy uses this held backing" sits at the point a
   list BINDS the copy (or before the `nothing_new` checks in the callers), not at the head of `update`. A bind of a copy
   over a held backing registers a use against the backing record regardless of the journal's clean bit.
4. **Level 2 is card-copy-or-refusal only** (refute required change 3). "Land first then B refreshes as today" is dropped:
   it gives B old bytes in that submission. Level 2 either plans the owner->B card copy (level 3 mechanism) or refuses the
   hold for that backing. There is no "land then refresh from title memory" leg.

**Named tests (must fail, through the batch, not by calling `update` by hand).**
- `holder::tests::a_published_clean_second_copy_gets_the_card_bytes_in_the_same_submission`: hold P through A; B at X2
  published and clean; one submission lands P and refreshes B; assert B's draw reads the new bytes IN THAT submission.
  **Control:** tell the note at the next submission's start (the port's `tend`); B reads old bytes and the test goes red.
- `holder::tests::a_remap_of_the_owners_address_still_tells_the_other_aliases`: hold P at X1..X3; remap X1 to Q; land P;
  assert X2 and X3 are noted. **Control:** use address-keyed `elsewhere(X1)`; X2/X3 never told, test red.
- `holder::tests::a_bind_of_a_copy_over_a_held_backing_is_seen_even_when_nothing_new`: B's range is clean at X2
  (`nothing_new` true); a list binds B over held P; assert the use is registered and the card copy planned. **Control:**
  put the hook at the head of `update`; `nothing_new` drops it, test red.

### P0-5. The branch point has silent holes; "port, as is" keeps them

**Sequence (CODE/CODE-absent).** The port's E had no mapping lock in `arm` (a title thread maps X4 between `beside_page`
and the first HELD bit; `view_added` finds nothing held; P held with X4 open). One page at two places of ONE buffer (a
constant page-mapping range, V6) was not refused by E. `held_in` took no copy; `FRESH` skipped the shared test; no
`pend_late`. H fixed these. **In the current tree the port is absent (2.8)**, so "port, as is" is void: the engine is
re-derived (S0a) and MUST carry H's fixes, re-read against this tree's hooks.

**Fix (DESIGN, re-derived engine, H's fixes required).**
1. **Mapping lock around closing.** `arm` takes the views' lock / `title_memory_remapping_in` across the whole close
   (the current tree's `VIEWS` write lock, inplace.rs 392; `watch::title_memory_remapping_in`). A title map of X4 during
   arming waits; `view_added` (the new-view hook) lands the backing first if it is held (MEM-A14 atomic replacement).
2. **Same-buffer two-places refusal at EVERY level.** A backing shown twice inside ONE copy's span (a constant
   page-mapping range) is refused (`pages_twice` within one buffer; `Views.pages` + the copy's span). S1-S6 keep it.
3. **`held_in` takes the copy**; the refresh-skip is per (copy, backing), not global. **Refusal cache** (P1-1): a refused
   backing is cached so it does not spend the budget every submission. **`pend_late`** exists in the engine.
4. **Declared-range pend only** (P1-5): after a title write, pend only what the in-flight writers DECLARED, not the whole
   64 KiB block.
5. The current tree's title touch never waits for a running writer (V5; the engine's `on_fault` lands completed flights
   and re-arms or lands late for running ones, no 2 s wait). S8 of -1 is dropped (done).

**Named tests (must fail).**
- `holder::tests::a_title_map_during_arming_is_not_left_open_over_a_held_backing` (two threads): arm P at X1..X3 while a
  title thread maps X4; assert X4 is closed or the hold refused, never held-with-X4-open. **Control:** drop the mapping
  lock from `arm`; X4 stays open, test red.
- `holder::tests::a_backing_shown_twice_inside_one_buffer_is_refused_at_every_level`: one copy's span shows P at two
  places; assert refused at levels 1, 2, 3. **Control:** remove the same-buffer check; level 3 holds it, test red.

### P0-6. The hold test proves nobody wrote since an asking; it does not prove the OWNER took the whole block

**Sequence (CODE).** An asking publishes whole 64 KiB blocks (`block_published` 3935) but the copy is cut to the refreshed
range: a page only partly in the range is copied in part and NOT noted in `copied` (the `Shadow::landed` 8025 check
`copied.pages[page] != 0`). The declared write may be 4 KiB; the whole block is held; every refresh of A leaves the whole
block alone. The title wrote at offset 32 KiB; S_n refreshes [0,4KiB); the block is held; S_n+1 reads [32,36KiB) through
A: the card has zeros or last time's bytes there for as long as held. Console: the title's bytes (CP-A25). Eager takes
them. Title memory stays right, so no CPU check sees it. The same test accepts an asking made by somebody else
(`arm_for_textures`, another copy at X1).

**Fix (DESIGN, identity model (e)/(f)).** The eligibility test is `Shadow::landed`'s, not `published` alone:
1. The owner took the WHOLE backing page (every 4 KiB page of the 64 KiB block noted in `copied.pages != 0`), at or after
   the block's last note (`>= before`), and it is published (`block_published`). This is exactly `Shadow::landed(block,
   before, now)` (8025) applied to the owner copy for the whole block.
2. OR take the whole block at the hold: if the owner's refresh was cut, the holder takes the rest of the block from title
   memory at the arm (a one-time 64 KiB read), notes it, then holds. The count R6 prints how much of the row this leaves.
3. The asking must be the OWNER's (or the holder's own take), not another copy's or the texture pass's: the generation
   (e) ties the take to the owner copy.

**Named test (must fail).** `holder::tests::a_cut_refresh_does_not_hold_a_block_the_owner_did_not_fully_take`: refresh
4 KiB of a 64 KiB block through A, declare a write, attempt the hold; assert refused (or the whole block taken at the
arm); then read another 4 KiB through A and assert the title's bytes there. **Control:** use `published` alone as the
test (the port's `decide`); the block is held with the untaken half stale, test red. A second control: accept another
copy's asking as the owner's take; test red.

---

## 4. Answers to P1-1 .. P1-10 (condensed, each with a test)

| P1 | Fix (DESIGN, current tree) | Named must-fail test |
|---|---|---|
| P1-1 S0 cannot produce its own bars | S0 evaluates the level-1 rule as a SHADOW decision and probes by it (a protection change in count mode); P0-1's pre-write hook and P1-3's mark apply to the probe; our faults do NOT feed the run latch; the refusal budget is lifted in the count build (a refused backing is cached, not re-spent every submission) | `holder::tests::the_count_probes_by_the_shadow_rule_and_caches_refusals`: a refused backing is not re-decided every submission; the probe arms 1-in-16 by the shadow rule. Control: no cache -> budget spent, "later" every submission |
| P1-3 kernel write races closing | the `g.kernel` range mark (6121) is set before the look and tested by `arm` under the stripe; the holder's `kernel_gate` (P0-1) bars closing during a fill; S3's read hook keeps the backing open during the call | `holder::tests::a_kernel_write_marks_the_backing_before_arm_can_close_it` (two threads). Control: arm ignores the mark -> the kernel write fails on no-access |
| P1-4 S1's recheck | "asks the owner's address only" means before closing EACH view and once after the loop; require `view_guard()` and `light()`; with `VICTORY_VIEW_GUARD=0` the owner's bit proves nothing -> refuse | `holder::tests::with_view_guard_off_the_hold_is_refused`. Control: hold with view_guard off -> another address writable, test red |
| P1-5 whole block in the air after a title write | pend only what the in-flight writers DECLARED (`in_flight` ranges), not the whole block; flights already in the air are owed nothing; the rest of the write faults into the guard and is noted | `holder::tests::after_a_title_write_only_declared_ranges_are_pended`. Control: pend the whole block -> submissions after the write read old title bytes |
| P1-6 late/notes/demotion keyed by owner address | key by BACKING (epoch d): `mapping_changed` drops late entries of a remapped address but the backing record survives; demotion is per backing, so S6 cannot hold a demoted backing again | `holder::tests::a_remap_of_the_owner_keeps_the_backings_late_entries_and_demotion`. Control: key by address -> late entries lost, test red |
| P1-7 others_hold 256-entry scan | use an exhaustive query by backing (`Views.pages` + `views_of_section`), not the 256 below; count disagreements | `holder::tests::a_large_buffer_under_256_smaller_ones_is_found_by_backing`. Control: the 256 scan misses it, test red |
| P1-8 card-copy receiver's CPU side and hashes | after a level-3 owner->B card copy, B's CPU side and hashes are set to those bytes (or B is noted `landed_ahead`), else B's next compare lands the owner's older bytes at its own fence | `holder::tests::a_copy_that_received_a_card_copy_does_not_land_older_bytes_at_its_next_compare`. Control: leave B's CPU side stale, test red |
| P1-9 binds without a refresh | count binds of a copy over a held backing with no refresh of that range in that submission (S0); the use hook at bind (P0-4) covers them | `holder::tests::every_bind_over_a_held_backing_registers_a_use`. Control: hook at update only -> a bind with nothing_new registers no use |
| P1-10 GPU-uncached not excluded | `decide` refuses class UNCACHED (`memclass::of_protection`); LD-A8/V8 forbid deferring it | `holder::tests::an_uncached_backing_is_never_held`. Control: drop the class gate, test red |

P2 items carried: shares are of DECISIONS not bytes (the count prints bytes, R10); hold only backings that landed bytes
lately (`landed_lately` 3941); level-0 cost (every hook tests `active()` first, no VIEWS lock on the refresh fast path);
count-mode cost (C1/C6 add a VIEWS read; do not read frame times from count runs); a new view is readable from the host's
map until `view_added` (land before the map, MEM-A14); page-mapping destinations are CPU-reachable (MEM-A22 reworded,
closing our views there is harmless); a DLL's VirtualProtect on a held backing opens it behind the record (count it, V9:
the exe imports none).

---

## 5. The heap on contiguous backing runs (point 4)

### 5.1 The measured D3D12 routes (MEASURED, inplace.rs:9-36, this PC, software adapter + the 5080 probe)

- `OpenExistingHeapFromAddress` (ID3D12Device3): the base of a WHOLE VirtualAlloc allocation, every page committed, one
  protection. Opening locks every page at once (256 MiB never touched: 70 ms, 256 MB working set).
- `OpenExistingHeapFromAddress1` (ID3D12Device13): any committed PART of an allocation, parts may overlap, the whole may
  be opened beside them. **It also takes a committed VIEW of a section.** Same lock cost.
- `OpenExistingHeapFromFileMapping`: a section made with **SEC_COMMIT**; refuses **SEC_RESERVE** (how xmem makes the
  pool, 1031). The heap is the SECTION, not a view: views may be unmapped, mapped elsewhere or made read-only, and the
  handle closed, with the heap alive. Opening locks nothing (256 MiB: 0.2 ms, no working set).
- The heap is a custom heap in PC memory (write-back pages, **pool L0**), shared and cross-adapter shared, **64 KiB
  aligned**. A buffer in it must have **ALLOW_CROSS_ADAPTER**; unordered access beside it is taken. A texture must be
  row-major, one level. **Tile mappings into such a heap are refused and REMOVE THE DEVICE: never call them.**
- While an ADDRESS heap stands, the title cannot decommit, release or protect the pages in it, nor unmap a view in it
  (`VirtualFree`/`VirtualProtect` fail **error 87**). Pages outside the opened part are free to change.

### 5.2 The run-based import, reconciled (DESIGN + THEIRS)

THEIRS opened the heap on contiguous physical backing runs (anonymous + shared-memfd 64 KiB imports), evolving from
per-page to runs. Our Windows equivalent of "import a backing run":

- **A section backing run** (the page pool, the WC pool): the run is a contiguous range of one section
  (`xmem::runs` 1173 already resolves it). The clean opening is `OpenExistingHeapFromFileMapping` on a **SEC_COMMIT**
  section: the heap is the backing, aliases are free, nothing locked, no error 87. This is the route that removes the
  storm: one heap per backing run, independent of how many addresses show it.
- **A private backing run** (the 32-bit graphics reservation's substrate runs, the 1.3 GB heap): the run is one
  MEM_PRIVATE allocation; `OpenExistingHeapFromAddress1` on the committed part (the substrate's `place_part` path). This
  is an ADDRESS heap: error 87 applies to its pages while open, so the holder's closing (PAGE_NOACCESS) and the guards'
  protect cannot touch the OPENED part. The substrate's `l0_dma_let_go` (1142) already waits flights then drops the heap
  before `back()` protects/releases.

### 5.3 The SEC_RESERVE pool: the reconciliation (DESIGN, counted)

The pool is SEC_RESERVE on Windows (xmem.rs:1031; SEC_COMMIT only on Wine). `OpenExistingHeapFromFileMapping` refuses it.
Three legal options, in preference order:

1. **Make the pool sections SEC_COMMIT** (change xmem.rs:1031). Then the file-mapping heap opens on the backing itself:
   aliases free, nothing locked, no error 87, the clean run import. **Contract-aligned:** the console assigns all physical
   pages at allocation (MEM-A1; KIT-MINE-2 V3 "use committed sections", forbids reserve-and-commit-later). **Cost:**
   commit charge for the whole pool up front (the WC pool ~1,790 MB; physical pages demand-zero on first touch). On this
   32 GB PC with ~2 GB free during runs, commit charge is the real constraint: **count it** (R11) before choosing. The
   current SEC_RESERVE + per-view commit is a host shortcut that avoids the charge; SEC_COMMIT trades charge for the clean
   heap. This is a title-visible-backing change only through a query (MEM-A33 SILENT, counted), not through behaviour.
2. **Keep SEC_RESERVE, open a COMMITTED VIEW of the section** via `OpenExistingHeapFromAddress` (the `section_by_view`
   path, 255/284). The view's pages must be committed first (`Section::window` 667 commits on demand; `commit_shown`
   708). This is an ADDRESS heap on OUR view: error 87 applies to our view's range. Whether `VirtualProtect` on a TITLE
   view of the same section fails while our view's heap stands is **GUESS, needs a card test** (the header's "pages
   outside the opened part are free" was measured on other allocations, not on sibling views of one section). If it
   fails, the guards and the holder cannot close the title's aliases -> this route is incompatible with the holder unless
   the heap is let go before every close (dear). **MEASURED commit-leak finding (247-250):** a heap on the section itself
   left 239 MB system commit after the process ended (5080, driver 616.56); one on a view left none. So by_view is the
   default for the section-itself route's leak, but it does not by itself solve SEC_RESERVE (reserved pages refused,
   E_INVALIDARG, 297-298).
3. **Keep SEC_RESERVE, open committed PARTS** via `OpenExistingHeapFromAddress1` per contiguous committed run. Address
   heap, error 87 per part, parts may overlap. The holder's closing must avoid the opened parts or let them go first.
   This is the substrate's current path; it opens only what is committed whole and private, which for section views
   means the committed-part runs, not the aliased title views.

**Recommendation (DESIGN):** option 1 (SEC_COMMIT pool + file-mapping heap) is the clean backing import and is
contract-aligned; it is gated on the commit-charge count R11 and a card test that the file-mapping heap survives alias
protect/unmap/remap (the header says it does; verify on the 5080 with the holder closing aliases). Option 2/3 are the
fallback if commit charge is prohibitive, with the alias-protect card test as the gate. **The holder's truth stays in the
owner's VRAM card buffer at levels 1-3 regardless**; the heap is for the upload (L0) and the eventual store side, gated
separately. The holder does not require opening the title's section as card memory to hold a backing.

### 5.4 Option D is dead on these heaps (MEASURED)

-1's option D (one heap per section, each title buffer a reserved buffer whose 64 KiB tiles point at the heap pages) is
**not buildable on an opened heap**: tile mappings into such a heap are refused and REMOVE THE DEVICE (inplace.rs:31-32).
Reserved-resource tile mappings work only on ordinary D3D12 heaps, not on address/file-mapping heaps over title memory.
So D's "aliases share card memory as they share physical pages" cannot be done by tile-mapping an imported backing. The
backing model gives the same sharing by ONE OWNER + card copies (level 3) instead, which is what B builds. D is recorded
dead on this driver; revive only if a driver/card test shows tile mappings into an imported heap are safe (none does).

### 5.5 The upload side (L0) under the backing model (DESIGN)

- For a section backing: once the heap opens on the backing run (5.3), `card_l0_dma_allows` (7459) gates `!allow_uav`
  etc.; dirty runs >= 512 B go `CopyBufferRegion` from the backing heap to the card buffer, no CPU copy. The eligibility
  gate changes from `private_whole` (mapping class) to "the backing run has an open heap" (backing class). The
  execution-time read weakness (CP-A25, FOX-ZEROCOPY-1) stays: L0 reads title memory when the submission runs, picture-
  gated, off by default.
- For a private backing: the substrate's run + address heap (unchanged).
- The asking cost: the section class uses the guards' clean bit (no walk); the private class uses GetWriteWatch by run
  (the substrate, ~3.5 us/MB under load, judged loss alone). The backing model does not add a walk for section pages.

---

## 6. The mechanism (option B, revised)

Switches (DESIGN): `VICTORY_HOLD_PAGES` = 0 (off, byte-identical) / count / 1 / 2 / 3, launch-only, declared
`launch_var!`. Read only when the engine is active. With 0 no backing record is made, no protection call is ours. The
substrate (`VICTORY_LOW_PRIVATE_WATCH`) and L0 (`VICTORY_LOW_L0_DMA`) stay independent switches; the holder does not
require them.

### 6.1 One backing, step by step (revised)

1. **Refresh.** The submission refreshes owner A's range. The asking makes the block clean at A's address and read-only
   at every other alias (guards `cover`/`protect_alias`). The backing record's `epoch` is current.
2. **Declared write.** `Plan::write` (engine, S0a) calls `decide` by BACKING. Eligibility (replaces -1's address tests):
   - the backing is a section page (or private run) at <= 64 aliases; A covers the whole block; not demoted; nothing
     pending; class not UNCACHED (P1-10); not shown twice inside one buffer (P0-5);
   - **the owner took the WHOLE block** at/after its last note and it is published (`Shadow::landed`, P0-6);
   - `backing.in_flight` is empty over ALL copies live and released, `newest == settled` (P0-2);
   - `view_guard()` and `light()` (P1-4); `kernel_gate` clear (P0-1);
   - level 1: no other copy over any alias. Level 2: other copies, card-copy-or-refusal only (P0-4). Level 3: other
     copies used, all plain card copies covering the block whole.
3. **Eager path left out.** `Plan::cut` takes the declared ranges out; the compare still runs and stores hashes; nothing
   fetched. Hold only backings that landed bytes lately (`landed_lately`, P2).
4. **Close.** `Plan::send` -> `arm` under the MAPPING LOCK (P0-5): one slot under every alias of the backing, each
   PAGE_NOACCESS, meant protection kept; the recheck asks the owner's address before EACH view and once after the loop
   (P1-4); the `g.kernel` mark and `kernel_gate` are tested (P1-3/P0-1); the slot is entered in the backing record.
5. **Written again.** A later submission writing through A raises `backing.newest`; no protection call.
6. **Another copy B uses the backing.** The use hook at BIND (before `nothing_new`, P0-4) registers the use. Level 2/3:
   the prelude copies owner->B on the card by backing offset (`plan_from_writers` pair list), queued behind every earlier
   submission; B noted current at `backing.version` via `landed_ahead` (P1-8). Refused -> the hold is refused for that
   backing (level 2 is card-copy-or-refusal, no land-then-refresh leg).
7. **B writes the backing** in a later plan: step 6's copy first, then B becomes owner (generation e), A noted behind;
   `backing.version` bumps. Two writers in one plan: refused, both eager.
8. **First CPU touch at any alias.** `on_fault` finds the backing by the faulting address (`Views.pages`), lands completed
   flights (no wait for running writers, V5/P0-5), reads the 64 KiB back on the copy queue, merges through `beside`,
   gives every alias its meant protection back. A write then meets the guard. The backing is demoted (eager for the run).
9. **After the landing.** The ahead note (P0-3) at every alias by backing; the owner noted up to date; the backing
   demoted. A kernel/DS write meets the pre-write hook (P0-1), not the post-fill notice.

### 6.2 Invariants (revised, keyed by backing)

- **I1 one truth.** For a backing, the truth is in title memory or in ONE owner's card buffer. One record per backing,
  changed under its lock.
- **I2 all aliases closed.** While held, every address in `Views.pages` for the backing is PAGE_NOACCESS. A new alias
  lands first (MEM-A14); a removed alias leaves the record; the section going releases it.
- **I3 no side write.** Nothing of ours writes the backing in title memory except the holder's own landing and the
  pre-write-hook landing (P0-1).
- **I4 no stale read of ours.** No code of ours reads a held backing from title memory (the texture pass reads through
  `read`, which lands first; the ahead note makes by-notice readers fault in, P0-3).
- **I5 current before use.** A non-owner copy is used on a held backing only after a card copy from the owner in that
  submission's prelude (level 2/3) or a refusal. Keyed by backing, told before the asking (P0-4).
- **I6 told after safe.** The title is shown fence F only when every backing written up to F is landed or closed at every
  alias with a slot that lands on touch; late backings land in `land_late(F)` before the title is told (LD-A7).
- **I7 no lost title write.** A backing is held only if no title write came through any alias since the owner's last take
  AND the owner took the whole block (P0-6); a write that faults on a held backing is made again after the landing.
- **I8 bounded.** No title thread waits for a running writer (V5); a touch lands completed flights and returns.
- **I9 level 0 identical.** With the switch off no record is made, no protection call is ours.
- **I10 fence order.** A landing piece never stores an older fence's bytes over a newer held one (P0-2); `in_flight`
  covers released copies.

I5 and I10 are the ones no fault catches; they rest on the use tracker and the fence order, the reason level 2 is
card-copy-or-refusal and the count comes first.

### 6.3 Stop rules (revised)

| Event | What happens | Line |
|---|---|---|
| Our own code faults on a held backing | lands, demoted; 8 in a run: holder off for the run | `page holder: off for the run, 8 faults of our own code` |
| A landing meets a held backing out of fence order | the piece is merged only into its own bytes, the owner re-noted; counted; 16 in a minute: off | `page holder: a piece met a held backing (fence ..)` |
| A landing through our view meets a held backing without the pre-write hook (I3) | debug assert; release: lands, counted, off | `page holder: a landing met a held backing` |
| Self-check in tend: an alias of a held backing is open (I2) | lands; off | `page holder: an alias of a held backing is open` |
| Card copy refused at level 2/3 | the hold is refused for that backing | `follow refused` |
| kernel_gate set during an arm | arm refuses | counted |

"Off for the run": no new backing held; held backings land as touched or by the idle sweep. Our faults in COUNT mode do
not feed the latch (P1-1).

### 6.4 The fallback

Today's eager copy. A backing returns to it by DEMOTED after its first landing (whoever asked), by LATE for one
submission, or by the run-wide latch. A demoted backing is decided Err(Demoted) and takes the eager path whole, no state
left in the record. Demotion is per backing (P1-6), so S6 cannot hold a demoted backing again.

---

## 7. Contract map (kit GDKX 10.0.26100.9661, own words; rule id -> what the design does -> status + test)

AL-1/AL-3 are our gdkx-findings ids (MAX-PORTGUARD-1: AL-1 a store through one view is a store at every view at once;
AL-3 map/unmap/remap); in docs/contracts they are MEM-A16 (aliases same bytes) and MEM-A14 (remap replaces). SY ids are
the older gdkx-findings sync numbering, now GX/LD in docs/contracts; cited by the current ids. MEM-7 (write tracking is
the kernel's page-table bookkeeping, queried by XMemGetWriteWatch) is the gdkx-findings id for the write-watch fact.

| Rule | What the design does | Status | Test (with a case that must fail) |
|---|---|---|---|
| **AL-1 / MEM-A16** (one memory per page at every address) | one home per backing; the landing writes the one section page through `beside`, every alias shows it; the ahead note tells every alias | KEPT | P0-3 texture test; `a_write_through_one_alias_is_seen_at_every_other` (xmem/watch existing) |
| **AL-3 / MEM-A14** (remap replaces atomically) | a new alias lands first under the mapping lock; the backing epoch bumps; the record survives a remap of the owner | KEPT | P0-4 remap test; P0-5 map-during-arm test |
| **MEM-A22** (page-mapping copy changes GPU tables only, CPU tables unchanged) | our destination views are closed/opened like the rest (harmless, CPU-reachable per the reworded A22); the copy is by backing | KEPT (no new deviation) | `copy_page_mappings_lets_a_title_map_run_between_ranges` (xmem existing); the holder's destination closing counted |
| **MEM-7** (write watch = kernel page-table bookkeeping) | section pages use the guards' clean bit, NOT a write-watch walk; private runs use GetWriteWatch by run; a card DMA write names 0 pages -> landings DECLARED to the backing | KEPT | the declared-landings test (SUBSTRATE-WIRE-1 s4); `every_cpu_write_in_a_private_run_is_reported` |
| **CP-A25** (bytes written before submit are what it reads) | the owner took the whole block (P0-6); the use hook before nothing_new (P0-4); in-flight refused (P0-2); the pre-write hook lands before a DS fill (P0-1) | KEPT for the holder; **UNPROVEN for L0 execution-time read** (picture gate, off by default) | P0-6 cut-refresh test; P0-4 same-submission test; L0 A/B picture check |
| **LD-A1** (one copy, GPU stores in place) | the holder keeps the truth in one owner buffer; a landing merges only what the card changed (title wins) | KEPT | `the_merge_stores_only_what_the_card_changed` (existing) |
| **LD-A2 / A3 / A7** (told only after landing; a stale read before is the title's fault) | I6: fence F shown only after its backings landed or closed; late backings land before the tell | KEPT | `the_title_is_told_only_after_every_piece_landed` (existing); the holder's land_late test |
| **LD-A8 / V8** (GPU-uncached never deferred) | class UNCACHED refused (P1-10) | KEPT | P1-10 uncached test |
| **LD-A11 / MEM-A26** (CPU reads of WC are legal) | a held WC backing lands at the first read (fault-in), never skipped by class | KEPT | `a_lazy_landing_is_put_in_title_memory_when_the_cpu_reads_it` (existing shape) |
| **LD-A14 / A15** (sub-dword writers; CPU+GPU same byte in flight) | the landing merges byte-exact for sub-dword writers (safecopy); a partial write keeps the card's other bytes; concurrent CPU+GPU is SILENT, counted | KEPT (merge); SILENT counted | `warp_a_partial_write_keeps_the_write_and_the_cards_other_bytes` (port test, re-derived) |
| **LD-A16** (REF to CP-A2/CP-A25/GX-A17; read moment SILENT) | the holder reads at the asking (submit), legal for lists no title wait holds back; L0 reads at execution (the known weakness) | KEPT for the holder; L0 UNPROVEN | CP-A25 tests; L0 picture gate |
| **LD-A27** (kernel reads of title memory: SILENT) | S3's `kernel_will_read` hook lands before a file write/send reads a held backing | KEPT (the guess: land before) | S3 file-write test |
| **WT-A1** (a title store never waits/faults) | the holder closes aliases (a fault on touch); this is STRICTER than the console (a guard fault is a host artefact). The touch lands completed flights with no wait for running writers (V5), so the wait is bounded to a read-back | SILENT (host tracking), stricter than kit; counted | the touch-latency count R7; `a_title_thread_goes_on_using_the_rest_of_a_private_run` |
| **WT-A9** (a store through the 3rd/60th alias counts) | the backing record covers all aliases; the note is backing-keyed, not address-keyed | KEPT | P0-4 remap test; `a_write_told_at_one_view_is_reported_at_the_others` (existing) |
| **WT-A14** (remap/unmap forgets what was kept) | the epoch bumps; stale views re-derived; late entries keyed by backing survive a remap of one alias | KEPT | P1-6 remap test |
| **WT-A20 / A22** (kernel/DS writers have no fault) | the pre-write hook by backing (P0-1); the kernel mark (P1-3); S3's read hook | KEPT | P0-1 DS test; P1-3 two-thread test |
| **WT-A26 / MEM-A33** (SILENT: host tracking, query backing) | no new title-visible change; the query reports the host type (counted, V3); SEC_COMMIT is a backing change visible only through a query | SILENT, counted | R8 query/protect count; V3's 0-calls bar |
| **MEM-A1 / A6** (commits not zeroed; pages assigned at allocation) | SEC_COMMIT pool is contract-aligned (V3); the holder does not zero; a backing shows what the physical page holds | KEPT | `bytes_go_in_and_out_with_the_pages` (substrate test) |
| **GX-A10 / A31** (fence before reuse/free) | the holder refuses while in_flight (P0-2); `title_memory_freeing` lets go heaps before free; the last fence governs authority | KEPT | P0-2 released-copy test; `freeing_waits_for_an_opening` (existing) |
| **DS-A27** (page list written before submit) | the DS request's page list is CPU-written before submit; the pre-write hook lands the destination backings first | KEPT | P0-1 DS test |
| **our rule: title wins** (stricter than kit) | a landing never stores a card byte over a title byte the card did not change | KEPT (stricter, stated) | `landings_and_title_bytes_going_in_keep_each_others_bytes` (existing) |
| **our rule: default off = byte-identical** | every hook behind active(); no record, no protection with the switch off | KEPT | `off_keeps_the_old_views` shape; level-0 identity test |
| **our rule: a must-fail per claim** | every P0/P1 test above names its positive control | KEPT | section 3/4 |

SILENT rules are not treated as licence: WT-A1's guard fault is counted (R7) and bounded (V5); MEM-A33's query backing is
counted (R8); LD-A15's concurrent write is counted (the would-blend counter); CP-A2's read moment for L0 is picture-gated.

---

## 8. The stage list (count first; nothing held before the bars)

One commit each, on `max/substrate-wire` (5e81405fd) or a fresh branch off it. Tests in `holder/tests.rs` unless said.
The engine is re-derived (2.8); the port bae0aa673 is the reference, H's fixes required.

| Stage | What (about lines) | Tests that fail without it | Log line | Model |
|---|---|---|---|---|
| **S0** | COUNT only: the shadow level-1 eligibility predicate over the existing tables (Views.pages, BUFFERS/LOOSE, guards published, Shadow::landed); census C1-C9 + R1-R10; probe 1-in-16 by the shadow rule with P0-1's pre-write hook and P1-3's mark; refusal cache; budget lifted; our faults not feeding the latch. NO engine, NO holding (400) | a backing at 3 aliases under 2 copies counts 1 backing 2 copies "other address"; a refused backing is cached; the probe arms by the shadow rule | `page holder count: ..` | Sonnet |
| **S0a** | The engine skeleton: `holder.rs` backing record (owner, aliases, epoch, generation, newest/settled, in_flight over released copies, kernel_gate, state); backing-keyed notes (replace elsewhere for held backings); the pre-write hook `kernel_will_write_pages`; the use hook at bind; same-buffer refusal; exhaustive overlap; UNCACHED refused; the mapping lock in arm; declared-range pend. Stores nothing, holds nothing (600) | P0-2 released-copy refusal; P0-1 pre-write landing; P0-4 backing-keyed note + bind hook; P0-5 map-during-arm + same-buffer; P1-7 exhaustive; P1-10 uncached | `page holder: engine ..` | Opus |
| **S1** | Level 1: the eligibility test = Shadow::landed (whole block, P0-6); the recheck per view + view_guard/light (P1-4); refusal cache; `VICTORY_HOLD_PAGES=1` (200) | P0-6 cut-refresh; a backing at 3 aliases asked at one is held; a title write through the second alias refuses | `not held: written` falls; `backings held` > 0 | Opus |
| **S2** | Up to 64 aliases: `beside_page_all` (the 8-address beside_page stays for the eager path, level 0 unchanged) (180) | a backing at 20 aliases held, all 20 closed; a touch at the 17th lands once, opens all | `not held: private` falls by 9-64 | Sonnet |
| **S3** | `kernel_will_read` + call sites in the runtime's file-write/send paths; the backing kept open during the call (P1-3). **Moves BEFORE S1** (refute) (150) | a file write from a held backing writes the card's bytes, does not fail | `landed without a fault (.. kernel ..)` | Sonnet |
| **S4** | Level 2: card-copy-or-refusal only (P0-4); the use tracker; a new copy joins the record instead of landing (400) | P0-4 same-submission test through the batch; a copy made over a held backing does not land it | `page holder: .. under 2+ copies, .. follow refused` | Opus |
| **S5** | Level 3: follow on the card by backing (plan_from_writers pair list, source/dest offsets by backing); the receiver's CPU side + hashes set (P1-8); refused falls back to S4 (400) | (card test) a reader copy at another alias reads the owner's bytes with no read-back; a refused copy is refused | `.. followed on the card` | Opus |
| **S6** | Writer hand-over between plans (generation e); two writers in one plan refused (300) | two copies write a backing in turn, a touch returns the later one's bytes; the same in one plan not held | `.. owner changed`, `not held: two writers` | Opus |
| **S7** | Stop rules: the latch, the self-check in tend, the fence-order assertion in piece_at (P0-2), the I3 assertion (200) | 8 faults latch off; an alias opened behind the record is found; an older piece never lands over a newer | the `page holder:` lines | Sonnet |
| **S8** | DROPPED (the no-wait touch is in the engine, V5/P0-5; H done) | - | - | - |
| **S9** | The backing heap for the upload/store side (section 5): SEC_COMMIT pool option + file-mapping heap, OR committed-part address heap; the alias-protect card test; R11 commit charge. Separate switch, after the holder's A/B (400) | the file-mapping heap survives alias protect/unmap/remap; the address heap's alias-protect behaviour measured | `backing heap: .. opened` | Opus |

Order of runs: S0, then ONE count run (rides with other count work; boot + drive + scene change, 32 and 256 lists).
S0a + S3 + S1 + S2 + S7 together, then one picture run (bar cutscene, indoor shadows: THEIRS trap) and one paired A/B.
S4, S5, S6 each need the count numbers C1/C6 to be worth building. S9 only after the holder's A/B and the card test.

**Bars before anything is held (the count run must show, refute R1-R10 + R11):**

| # | Count | Bar |
|---|---|---|
| R1 | DS/physical-page writes meeting a would-be-held backing | printed; >0 makes P0-1 a must (it is one anyway) |
| R2 | Would-be-held backings with another copy's write in the air: live / released / missed by the 256 scan | 0 held |
| R3 | Eager pieces landing into a would-be-held backing, older/newer than its writers | 0 older after the fence-order fix |
| R4 | Would-be-held backings under a placed texture slot or read by the by-address arena | 0 held, or noted (P0-3) |
| R5 | Backings shown twice inside one buffer | 0 held |
| R6 | Level-1 passes whose owner did not take the whole block at/after its last note (P0-6) | 0 held after the fix; prints how much of the row is left |
| R7 | Title touches, read/write apart; with a running writer; at bytes outside the declared range (P1-5) | <=20 a frame; <1% early |
| R8 | Kernel accesses, foreign protection/query calls meeting a would-be-held backing | 0 outside the hook |
| R9 | Remaps of an owner's address while held or late | printed |
| R10 | MB put a frame of would-be-held backings, by aliases 3-8 / 9-64, and backings that put nothing | >=2 MB |
| R11 | Commit charge of the SEC_COMMIT pool option (section 5.3) vs free RAM during runs | printed; the option is chosen only if charge fits |

C1-C9 of -1 section 4.4 are kept (pages by aliases/copies, the "written" split, would-be-held MB, probe touches, early
touches, uses through another copy, addresses per backing, kernel/mapping/query meetings, the V7 copy-up saving). The
count's own cost is printed; frame times are NOT read from count runs (P2).

---

## 9. The stretch at 256 (unchanged honesty)

The bug (MEASURED 11-29/11-30): a copy-back of frame N lands after frame N+1's data is in the memory. Late landings that
disappear under the holder: a held backing nobody touches never lands late; a touched one lands inside the touch before
the title's access goes on. Late landings that remain: every backing not held (the private write-combined allocation,
15.1 MB / 59% of bytes, refused section backings, texels); early touches (a touch while the writer is in the air sends the
backing eager for that submission); demoted backings (the ones the CPU writes every frame end up eager, exactly the ones a
late landing can corrupt). THEIRS (#462) names the skinning output, write-combined, ~25 MB, as the stretch memory; GUESS
here that is the private allocation, which this design does not hold. **The section holder is not expected to make 256
clean by itself.** S0 counts landed MB a frame by backing class (section/private) of pieces that land after a title write
to the same backing since their submission. The private class is the substrate/in-place route's problem (W4A), not this
design's.

---

## 10. What is ready, what needs native detail, what was NOT checked

### Ready to build now
- **S0 (the count stage)** on the current tree (build-substrate-wire 5e81405fd): the shadow level-1 eligibility predicate
  over the existing backing tables, the census C1-C9/R1-R11, the probe by the shadow rule with P0-1's pre-write hook and
  P1-3's mark, the refusal cache, the lifted budget, our faults not feeding the latch. No engine, no holding, no
  title-visible byte change. One Sonnet commit + independent review + MAX diff read, then one count run. This is the only
  thing the refute permits and the only thing this revision proposes to build before the re-refute.

### Still needs native detail (asked of procotos-art, foxhound#413 issuecomment-7333120138, not in hand)
- The **mapping epoch** invalidation specifics: what exactly bumps it, what stale state it drops (GPU VAs, card-copy
  plans, placed buffers), and how it interacts with a remap that keeps the backing.
- The **resource/view generation** specifics: how a released resource's in-flight writes are tracked until landed, and
  how a new alias joins the owner without a fallback.
- The **last-fence-per-backing contract**: the exact authority rule (when the owner buffer is authoritative vs title
  memory) and the read-through-alias sync (the "semaphore" we do not attach). Our 1.4 is a DESIGN reconstruction; theirs
  may differ in the ordering details.
- The **contiguous run import** specifics: anonymous vs shared-memfd 64 KiB, how runs are coalesced/split on remap, and
  how a CPU/DMA write to an imported page is made safe (the pre-write hook equivalent). Our section 5 reconciles with the
  Windows routes; their Linux memfd path is not directly portable, the identity model is.
- Until these arrive, the epoch/generation/fence fields are DESIGN (labelled), verified only by our own must-fail tests,
  not by native equivalence.

### NOT checked (honest)
- No build, no run, no card test, no check.py by this revision (documents only). Every CODE line was read or located in
  build-substrate-wire; the engine (S0a) does not exist yet, so its hooks are DESIGN, not verified compiles.
- The **alias-protect behaviour under an address heap on a sibling view** (section 5.3 option 2): GUESS, needs a card test
  on the 5080. The header's "pages outside the opened part are free" was not measured on sibling views of one section.
- The **SEC_COMMIT commit charge** of the pool option (R11): not measured; the pool is ~1,790 MB WC + other sections; the
  charge during a run with ~2 GB free is the gate.
- The **by-address arena (`memory.rs`) readers** of a held backing (P0-3's alternative refusal): not traced; the ahead
  note is the preferred fix, the refusal is the fallback if the arena cannot be fully traced.
- The **texture pass's repeated looks (fingerprints)** and whether they bound P0-3: not checked.
- **Every path that writes a copy's card buffer** (the level-3 receiver's hashes, P1-8): the fix is specified, the full
  set of writers not enumerated.
- **How title compute and DMA queues map onto the one direct queue** (host.rs): not checked; the fence order (P0-2)
  assumes the relay's landing order, the queue mapping may add cases.
- **Whether a released buffer's flights are common on these section backings**: R2 counts it; not known yet.
- **The driver's behaviour for a copy queue reading a buffer the direct queue writes** (the level-3 card copy): GUESS,
  the card test S5 answers it.
- **The native epoch/generation/fence/run patch** itself: THEIRS, relayed, not read by us; section 10's questions are open.
- **Exa**: not connected this session; no web verification of the driver facts (the tree's MEASURED header and card tests
  are the source). The D3D12 spec mirror (`ref/api-docs`) was not needed: the heap routes are the tree's own measurements.
- The **lock order** of the new backing record lock vs mapping/guard/pending/flight locks: intended order stated (1.2),
  not proven acyclic; the independent review must check it (MAX-MORNING item 7's open lock question).
- The census raw lines and the port's 24 tests (H): not run by this revision.

---

## Sources used (per the look-first rule)

- **graphify-notes** (docs/graph/notes): the section-holder topic, MAX-ALIASCARD-1, MAX-FREEZE-LOCK-1 (the lock holders),
  the PHYSICAL/GUARDS lock notes. Used before planning.
- **graphify-code** (docs/graph/src-current, stale for fox-all): lookup_with/BUFFERS/LOOSE/others_hold/beside/
  private_whole/place_part/open_section; every line re-read in build-substrate-wire.
- **graphify-kit** ([kit-dir:29a184b6]): XMemMapPhysicalPages, XMemGetWriteWatch/Reset/Resume, physical-page
  allocation, page tables (the pages behind MEM-A12/A14/A16, MEM-7). The rules are cited from docs/contracts (our words).
- **docs/contracts**: MEM.md (A1/A6/A14/A16/A22/A26/A33), LD.md (A1/A2/A3/A7/A8/A11/A14/A15/A16/A27), CP.md (A2/A25),
  WT.md (A1/A9/A14/A20/A22/A26), GX.md (A10/A12/A17/A31), DS.md (A27). AL-1/AL-3/MEM-7/SY from the gdkx-findings ids
  (MAX-PORTGUARD-1, MAX-LOWPRIVATE-1, PROJECT.md subsystem table).
- **docs/anchors**: CODEBASE_MAP.md, LOCK_ORDER.md (the record lock's intended order).
- **Notes read**: ZEROCOPY-SECTION-HOLDER.md (the design + REFUTE, full), MAX-HOLDER-1/2 (the freeze/lock cost context),
  ONDEMAND-ALIAS-1 (the unmap/remap alias hole + the must-fail test shape), COPYUP-SECTION-1 + REFUTE (the sampled-blocks
  dead end, the asking-cost ceilings), HAND-NICK-ZEROCOPY (the scope mismatch + the questions), MAX-LOWPRIVATE-1 (the
  substrate + card tests + asking cost), FOX-ZEROCOPY-1 (the L0/WC_BAR consumers), SUBSTRATE-WIRE-1 (the current-tree
  port + the L0 chain + the heap-lifetime fix), ZEROCOPY-KIT-MINE-2 (V1/V3/V5/V6/V7/V8/V9/V11), MAX-MORNING, WORKBOARD
  tail (03:3x-04:4x: the live 0-heaps log, the procotos-art diagnosis, the user's confirmation).
- **Code read in build-substrate-wire @ 5e81405fd**: shadow.rs (BUFFERS 9191, LOOSE 9913, lookup_with 9408, register
  9259, others_hold 9291, landed 8025, landed_ahead 8055, update 6813, take_landed_in 7141, card_l0_dma_allows 7459,
  try_open_low_l0_dma 1074, l0_dma_let_go 1142, wc_bar_wants 1247); inplace.rs (header 9-36, place_part 120, place_for
  136, title_memory_freeing 183, From 215, open 225, section_by_view 255, open_section 273, Views 361, title_memory_view
  432, views_gone 452, any_view 484, has_alias 493, shown_elsewhere 512, pages_of 535, views_of_section 550, beside 667,
  beside_page 703, private_whole 732); land.rs (Notes 586, ahead 636, flush 649, piece 687, piece_at 704); watch.rs
  (elsewhere 1522, ask_run 1533, put_beside 2218, published 2629, landing 3805, landed_beside 3843, note_landed 3882,
  block_published 3935, written_since_taken 3954, guard 4098, MANY_VIEWS 4786, cover 4806, protect_alias 4838, open 4977,
  kernel_writing 6102, came_back 6417); host.rs (under_others 5281, REFRESH_FROM_WRITERS 5397, plan_from_writers 11217,
  nothing_new sites 14900-15642, copy_mapped 15679, write_mapped 15926); lazy.rs (LAZY_LAND 99, Slot 155, slot_for 332,
  land 487, land_ahead 652, land_range 703, on_fault 935); xmem.rs (Section 643, window 667, runs 1173, write_physical
  1224, page_window 1291, shown_at 1320, pages_written 1361, map_alias 1827, section creation 1024-1031); dstorage.rs
  (into_pages 2405, page_window/fill/drop/pages_written 2413-2439).
- **Exa**: not connected (no exa tool this session); stated per source. The driver/D3D12 facts are the tree's MEASURED
  header and card tests, not web text.
