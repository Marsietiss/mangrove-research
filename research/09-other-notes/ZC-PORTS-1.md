# ZC-PORTS-1: three zero-copy ideas, in our own code (2026-12-03)

Implementation sub-agent handback. Worktree `mangrove-zero-copy-audit\build-zc-ports`, branch
`max/zc-ports`, base `8c2ad1e` (L5/PB-14). Source of the ideas: VAEL-AUDIT-1.md. Ideas only: no donor
code, comments, names or structure were taken. The donor clone was read for one function (the
fresh-slice idea) and nothing from it was executed. No kit text. No game, no push, no merge, no
subagents.

## Commits (each behind a switch, OFF by default; one change per commit)

| SHA | Change | Switch (default) |
|---|---|---|
| `7b3999b` | xmem: lay fresh pages of the 32-bit graphics reservation in section order | `VICTORY_LOW_IN_ORDER` (0) |
| `4782a6d` | gpu: reserve low address room at start for our own section views | `VICTORY_LOW_ROOM_MB` (0) |
| `9d9996a` | memclass: C4 self-audit regression test (test only, no behaviour change) | none |
| `2739b26` | shadow: ledger of landed copies refreshed without the echo compare, by reason | `VICTORY_LAND_ECHO_LEDGER` (0) |

Also `tools\check-groups.json`: new single-threaded groups `memclass`, `lowroom`, `inorder` (none of
these modules had one).

## Idea 2 (PRIORITY 1): fresh-slice reorder, `7b3999b`

What it does in our tree:
- `crates/victory-hle/src/modules/xmem/inorder.rs` (new). `reserved` (:106) notes the 32-bit graphics
  placeholder (16..512 MiB, same criteria as the substrate's). `before_map` (:147) runs inside
  `XMemMapPhysicalPages` with the views lock held (`xmem.rs:1661`). It takes the page table WRITE lock.
  `arrange` (:170) gives each page number of a call into the reservation the section slice whose index
  equals its page offset in the reservation. It does this by exchanging slice indices with the number
  that holds the target slice, and only when BOTH slices are fresh. Calls are left alone (and counted)
  when pages come from several sections, a number appears twice in the call, or the target runs past
  the section's end. After the arrangement every page of the call is marked used.
- Freshness: `Section::fresh` (`xmem.rs:792`) = used bit clear AND commit bit clear. The used bitmap is
  allocated only with the switch on (`xmem.rs:1132`; an empty box otherwise, so no allocation on the
  OFF path). It is set by `Section::touch` (:779), which is a no-op on an empty box, at:
  - `runs()` `xmem.rs:1264`: the page lookup of EVERY runtime write (DirectStorage `write_physical` and
    `page_window`, the substrate's `lowprivate::write`), under the page table READ lock, before the
    bytes go;
  - `show()` `xmem.rs:2487`: every mapping of a slice into a title view (plain maps, scatter, page-mapping
    copies);
  - `before_map` itself, for every page of a mapping call.
  The exchange holds the page table WRITE lock plus the views lock, so it is ordered wholly before or
  wholly after every lookup that marks.
- Effect: a reservation the title maps out of address order becomes one in-order stretch of its
  section, so the GPU side's `cover_in` (`crates/victory-gpu/src/inplace.rs:661`) returns `Run` and not
  `Scattered`.

Reachability, stated plainly (review standard). In our tree the `Scattered` verdict feeds:
- `inplace::beside` (`inplace.rs:677`, used by landings at `land.rs:728`): a scattered range gets no
  beside view and lands through the guarded title address instead. With the reorder that becomes `Run`.
- the census kind 2 (`inplace.rs:1301`).
It does NOT remove a copy fallback that executes today. `place_for` (`inplace.rs:141`) refuses ALL view
memory (`Cover != None`), whatever the layout. The L0 DMA path works on the substrate's private memory
(`VICTORY_LOW_PRIVATE_WATCH`), where the reservation has no views at all. The copy is avoided only
when route 1's view-A heap exists and places buffers at `(section, offset)`, and that is not built
(WRITE-PREVENTION-ROUTES-1 row 1, "I_Lim (build)"). So the reorder is the layout precondition for route 1
(PB-6: one allocation, one heap), not a zero-copy win by itself. I_Lim (route 1 not built).

### The fresh question (the audit's U_Lim): answered for our code
- **The commit bit alone does NOT cover kernel-path writes in our tree.** `View::map`
  (`xmem.rs:1224-1225`) commits with `commit()` and never sets the section's commit bit. It is the write
  path whenever the section's kept view is off (`VICTORY_SECTION_WINDOW=0`), refused by the host, or out
  of range. Under Wine `commit()` is a no-op and sections are committed whole. A commit-bit-only
  freshness test would therefore swap a slice that DirectStorage already filled. The title would then
  read those bytes at the wrong address (a title-visible corruption).
- The used bit closes this for every path that reaches section bytes through the page table, which in
  our tree is all of them. I grepped every use of a section handle in xmem/lowprivate: `Section::window`,
  `View::map`, `show`, and lowprivate's copy in/out (these work on slices that are already mapped).
- MUST-FAIL (kernel path): `in_order_never_moves_a_slice_a_kernel_write_reached`. A test-only switch
  turns the kept view off. The test first asserts that the commit bit is CLEAR after the write. With the
  freshness test cut back to commit bit only, it fails: `left: 0 right: 171` (0xab). The written page
  number shows zeros where it was mapped, because its slice was moved.
- U_Lim that remains: writes into section pages that bypass the page table. None exist in our tree
  today. Route 1 would add one: a heap on view A lets the GPU write any slice of the section. Before
  route 1 places buffers, it must either mark used at placement or never place over unmapped addresses.

### Tests and must-fails (P1)
- `in_order_lays_a_reservation_mapped_out_of_order_as_one_stretch`: 256 pages, second half mapped first.
  It asserts places 0..255 in order and that the counters moved. MUST-FAIL with the `before_map` call
  removed: places come out as `[128..255, 0..127]` (1 of 3 tests failed for that reason; the kernel
  test also failed there, on its counter, because nothing was looked at).
- `in_order_never_moves_a_slice_a_kernel_write_reached`: above. MUST-FAIL count: 1 failed, 2 passed.
- `in_order_off_leaves_the_title_s_order`: switch off, no used bitmap, nothing noted, the title's order.
- Counters (`inorder.rs` `stat`): reservations noted, calls looked at, pages in place, moved, refused
  as used, refused as committed-only, calls not one section, calls with a number twice. NOTED = 0 or
  CALLS = 0 means "not looked at", not "nothing to do". With the switch on, the positive control is the
  info line at the first reservation and at each move.

## Idea 1 (PRIORITY 2): low address room, `4782a6d`

Form built: **a reserve for OUR OWN views only.** The title never sees it.
- `crates/victory-gpu/src/lowroom.rs`. `low_room_at_start` (:181) is called in the `Run` command before
  anything else (`apps/victory/src/main.rs:275`, re-exported at `crates/victory-hle/src/lib.rs:43`). With
  `VICTORY_LOW_ROOM_MB=N` it reserves ONE placeholder of N MiB, top down, below 4 GiB (`Room::reserve`
  :76, `MEM_TOP_DOWN` :96). The log then says, at start, either where the room is or loudly that there
  is none.
- Gate = PB-14/G-12, the SAME verified predicate as the L0 span: `fits` (:49) calls `l0_span_allowed`
  (at least 16 MiB, exclusive end at or below 4 GiB). It applies to the room (an ask under 16 MiB is
  refused before the host is asked; a host answer outside the gate is released) and to every piece
  (`take` :116). This adds the 16 MiB floor the donor lacks.
- Consumer: `inplace::open_section` by view (`inplace.rs:291`) maps the whole-section view into a piece
  of the room (`view_of_section` :218) when a room exists. Otherwise it maps as before. PB-6 is kept:
  view A stays one view of the whole section, one heap.
- No give-back (the donor's C5/C6 are not reproduced). Each piece costs one split call, all or nothing;
  the room only shrinks. Every outcome is counted (taken, refused by the gate, refused for room, split
  refused, not mapped).
- What the title observes: nothing of the views. INDIRECTLY, the room occupies low VA. Our host places
  the title's 32-bit reservations bottom-up in (0, 4 GiB) (`xmem.rs` `address_range`), so a top-down
  room normally leaves them where they were. Where low VA is short, the title's 32-bit reservation could
  land elsewhere or be refused (error 8). That is why the switch is off by default. U_Lim until measured.
- NOT built (needs user sign-off): serving the TITLE's own reservation from a pool. That would change
  the title's heap address (the donor's C8).
- Reachability today: in production, `open_section` is reached only by the in-place probe
  (`VICTORY_INPLACE_PROBE`, its cost step with a section of `VICTORY_INPLACE_PROBE_MB`, 64 by default).
  Route 1's view A is not built.
- Tests: `the_low_room_gate_is_the_16_mib_floor_and_the_4_gib_ceiling`,
  `a_low_room_lies_below_4_gib_and_cuts_only_gated_pieces` (a section view in a piece shows the bytes
  another view wrote), `without_a_room_no_view_is_taken`, and in inplace
  `warp_a_section_heap_opens_on_a_view_in_the_low_room` (software adapter).
- MUST-FAIL 1 (gate removed from `take`): 2 failed. `left: Some(4211081216) right: None` ("under 16 MiB:
  the old path"), and the warp test fails "under the gate: not in the room".
- MUST-FAIL 2 (room branch removed from `open_section`): exactly the warp test fails: "the view lies in
  the room, below 4 GiB: 0x21bd7db0000".
- NEW FACT (software adapter only): in must-fail 2 the by-view heap opened on a view ABOVE 4 GiB
  (0x21bd7db0000) without error. The code note at `inplace.rs` open_section ("a view above 4 GiB is
  refused") is therefore not true of WARP. Whether the RTX 5080 refuses it is U_Lim. Measurement M2
  below settles whether the room is needed at all.

## Idea 3 (PRIORITY 3): the PB-18 order. Our order is already correct; ledger added, `2739b26`

- Our counterpart is the landing echo (`VICTORY_LAND_ECHO`). Landed pages are noted
  (`note_landing`). The compare runs inside the refresh, `copy_stale` (`shadow.rs:8069`) ->
  `take_landed_in` (`shadow.rs:8145`, compare at :8195). That happens AFTER the write-watch asking (with
  reset) that named the pages. A title store after that asking is named by the next one. A store before
  the read shows up in the byte compare. Equal 4 KiB pages are left out, unequal ones are copied whole.
  Byte compare, not a hash. This is arm-then-compare, so PB-18, PB-12 and PB-13 are kept. Nothing in
  that order was changed.
- The reasons were conflated: `ECHO[0..1]` and `LANDED_LOOK` say what WAS compared, but the gate at
  `shadow.rs:8255` sent noted landings to a whole copy with no count. So zero echo bytes could not be
  told apart from "never compared". Adopted with `VICTORY_LAND_ECHO_LEDGER`: `ECHO_SKIP` (:4585) counts
  bytes by the first shut gate (`echo_skip_reason` :4588): not held before / no card copy / echo off /
  up check on. Logged beside the echo line (`host/traffic.rs`).
- Test `a_landing_copied_without_the_echo_compare_is_counted_by_reason` (`shadow.rs:5615`): the reason
  order; ledger off counts 0; ledger on counts the bytes under "no card copy". MUST-FAIL with the call
  removed: 1 failed, "ledger on: the bytes under 'no card copy', got 0".

## C4 self-audit: NOT present in our tree (`9d9996a`, test only)

- The donor's class: merged read-only records, plus a whole free that removes only a record STARTING at
  the base. That leaves a released neighbour GPU-RO, so declared shader writes are clipped and lost
  (PB-12).
- Ours (`crates/victory-gpu/src/memclass.rs`): records are stored exact (`cut` then insert, :148-149,
  never merged; only `pieces()` joins them, in its answer). A whole release (len 0) resolves its end
  from the exact RESERVATION record (:194), or else from the record containing the base. Any title
  allocation at an address (reserve, commit, placeholder part) re-records the asked protection, and no
  GPU bits record as CPU_ONLY. Unrecorded frees (`XMemFreeDefault` 32-bit) cover memory already marked
  unknown. The asymmetric case found over-removes: a free by a placeholder's base before its parts are
  replaced cuts the whole reservation, so the parts become UNKNOWN and are copied back (the safe
  direction).
- Regression test `a_released_neighbour_of_a_read_only_reservation_is_not_left_read_only` (:919). It
  MUST-FAIL under the donor's rule (merge on insert plus a free that removes only a record starting at
  the base): 1 failed, `left: [(a, a+0x40000, GPU_RO)] right: [(a, b, GPU_RO), (b, b+0x20000, UNKNOWN)]`.
  Merging alone does NOT fail it, because our free resolves by the reservation record. That is the
  structural reason we are safe.
- Not checked: the title racing itself (a writable mark against a read-only insert on the same range).
  The audit rated it low priority.

## Report only

- Idea 4 (tail-trimmed asking): we have the same failure class. `kernel_written_in` (`watch.rs:718`) asks
  whole 64 KiB pages. An allocation whose committed end is not on 64 KiB fails the asking. `writes`
  (`watch.rs:1971-2001`) then turns `None` into the guards (view memory) or `None`, which means copy
  whole (PB-11, fail closed, no loss, cost only). A trimmed retry would recover PB-22 coverage. How
  often the title hits it is U_Lim (the census does not count it). Not implemented: not trivial in
  `watch.rs`, and the lock group is heavy.
- Idea 5 (indexed ahead lookup): no gain for us. Our `covers` (`watch.rs:916`) is already a binary search
  (`partition_point`) over sorted, merged ahead ranges.

## Regression gate

`python -I tools\check.py <W>\mangrove-zero-copy-audit\build-zc-ports --base 8c2ad1e`, run to completion:

> - 05:32 CHECK build-zc-ports 2739b2631 vs base 8c2ad1e1d: unified_back 6/0; keep_left 0/0 (NO TESTS RAN); shadow 123/0; inplace 16/0; smoke 339/0; cpuonly_count 0/0 (NO TESTS RAN); heap_probe 0/0 (NO TESTS RAN); blockcount 0/0 (NO TESTS RAN); readcensus 10/0; memclass 8/0; lowroom 4/0; inorder 3/0; NO NEW FAILURES; log check-logs\20261203-052809-build-zc-ports.log

The four NO TESTS RAN groups are NOT EXERCISED, not passes. Their filters (`shadow::keep_left_tests`,
`cpuonly_count`, `heap_probe::`, `blockcount`) name modules that the 8c2ad1e line does not carry, so no
test of theirs exists in this tree. They were selected only because their path lists contain
shadow.rs, lib.rs or memclass.rs. The new groups `memclass`, `lowroom` and `inorder` ran all of their
tests (8, 4 and 3). The shadow group (123) includes the ledger test, and inplace (16) includes the
warp low-room test.

Worktree path: the worktree is `W\mangrove-zero-copy-audit\build-zc-ports` (created relative to the
repo), not `W\build-zc-ports`.

## Proposed measurement for MAX (one game run each, heavy spot, matched draws)

- M1 (`VICTORY_LOW_IN_ORDER=1`, with views, substrate off): the inorder line shows calls > 0 and moved
  > 0 into the 185 MB reservation, and USED/COMMITTED refusals stay at 0 at map time. The census line
  "view memory, scattered pages" should drop to 0 and "one run of a section" should rise by the same
  bytes; landings beside (`land` BESIDE) should rise. ms/frame against the same build with the switch
  off. The user checks the picture: any title-visible effect would be wrong bytes at load.
- M2 (`VICTORY_LOW_ROOM_MB=256 VICTORY_INPLACE_PROBE=1 VICTORY_INPLACE_PROBE_MB=192`): the start line
  says where the room is. The probe's section-heap cost step opens on a view in the room. Run it once
  with the room and once without: does the 5080 refuse a by-view heap above 4 GiB (the code note) or not
  (as WARP does)? Also confirm the title's 32-bit reservation address and success are the same with and
  without the room (its "title memory asked for as protection ... flags 0x7" line).
- M3 (`VICTORY_LAND_ECHO_LEDGER=1`): with landings, the four skip buckets per frame next to the echo
  bytes. A large "not held before" or "no card copy" share sizes what the echo misses.
