# RING-POOL-HOST-REFUTE-A: independent refute, lens A (contract and data loss)

Target: W\RING-POOL-HOST-DESIGN-1.md (design handed back 18:4x, 2026-12-02).
Code read: build-ringbook, head `20ab4459761d6a03ff882916e9abe31d06851451` (the design's stated head `20ab44597`).
Refuter: lens A only. Documents only: no code, no build, no run, no exe, no subagents. Nothing in this
file was measured here; every claim is CODE (a line in the tree), DOC (a contract rule), MEASURED (a
run already in the board/handoff, cited), or GUESS. Limitation labels H_Lim / I_Lim / U_Lim per the
hard rule.

Sources used before reading files by hand: graphify-notes (queries: upload pool / tiled heap / alias
give-back; LOW_PRIVATE_WATCH runs and counters) -> MAX-LOWPRIVATE-1.md (the measured 5-run private
history), WORKBOARD lines 1506 and 2712-2729, MAX-MORNING.md; graphify-code (XMemVirtualAlloc,
XMemMapPhysicalPages, private_whole, place_part, low_private_part, watch/lowprivate tests); then the
code graph snapshot was NOT re-walked: the lines below were read in the worktree itself, because the
graph snapshot (`src-current`) predates `20ab44597` and the design's claims are about those bodies.
graphify-kit was used only through W docs/contracts (MEM, WT, CP, GX, LD), which cite the kit pages;
no kit page was re-opened for this lens because every rule used here is already cited there. Exa not
used: no driver or web fact is needed to refute this design; the questions are our own code and our
own measured canary.

Contract files used: repo `docs/contracts/zero-copy.md` (PB-1..23) and W `docs/contracts/` (MEM-A5,
A6, A8, A13, A14, A16, A17, A21, A22, A29, A30; WT-A1, A3, A9, A14, A19, A20, A22; CP-A25, CP-A2;
GX-A10, GX-A23, GX-A31). AL-1/AL-3 are the PB file's own citations of MEM-A16.

## Verdict

**BUILD THE COUNT ONLY.**

Stage 1 (`VICTORY_POOL_COUNT`, count only, no title-visible change) is safe to build and is the right
next step: it answers the three questions this refute cannot (alias rate, unmap rate, pool share of
preparing).

Stage 2 as written is **DO NOT BUILD** until P0-1 and P0-2 are answered in the text with named
must-fail tests. Both are in the design's central claims, not in its details:

- P0-1: mode S does not keep the PB-18 flight snapshot for L0 direct runs. That is the exact
  configuration that MEASURED FAILED the card canary (run 070512), and the tree's own header says
  the copy reads the source at submission execution, not at prepare.
- P0-2: the fail-closed give-back (the design's only answer to PB-1/2/3) cannot return the pool to
  a placeholder with the host call the design names, per piece or whole. Without it, PB-2 and PB-11
  have no executable path, and the region is left committed-private with a heap dropped.

Neither P0 touches stage 1. Stage 2 can be rewritten around both (see the smallest fixes).

---

## P0 findings

### P0-1. Mode S is not a flight snapshot for L0 direct runs; it is the measured PB-18 failure

Design text: section 2.5 says "GPU-RO dirty runs L0 DMA from the region (CopyBufferRegion, no CPU
copy)" and "Refresh brings the copy up to date at submit time (CP-A25): the copy is the flight-private
snapshot (PB-18 KEPT)". Section 4, M20, says "Mode S must PASS it (the copy is the snapshot)".

CODE, the copy is a queued GPU copy over live source:
- `crates/victory-gpu/src/host/send.rs:942`: `list.CopyBufferRegion(&shadow.buffer, a, &l0, src, n)`,
  recorded into the submission's own command list. The list runs when the queue reaches it, after
  `submit` returned (`send.rs:935-943`, `send.rs:909-920`). The prompt variant does the same on its own
  list, sent at once, `send.rs:365-414` (`CopyBufferRegion` at `:384`).
- `crates/victory-gpu/src/host/send.rs:796-826`: the L0 runs are only laid out at prepare; no bytes
  are taken there.
- `crates/victory-gpu/src/shadow.rs:1019-1028`, the tree's own header: "the copy reads title memory
  when the submission runs, not when it was prepared, so a title CPU store after the submit call
  reaches that submission (CP-A25 is weaker; VICTORY_SEND_OWN's snapshot is what the other path
  gives)". That is the design's mode S sentence refuted by the code it reuses.
- `crates/victory-gpu/src/shadow.rs:1642-1683`: `VICTORY_L0_EPOCH_CLASS` exists precisely for this
  (off by default; "a run may go straight from the title's memory only from a source declared
  immutable"; `stable: AtomicBool::new(false)` at `:1419` and `:1469`, so with the class on nothing in
  tree is declared immutable and nothing goes direct).

MEASURED: MAX-MORNING 08:3x, run 070512: "1 heap on the 27 MiB GPU-RO ring, 3.9 MB/frame direct,
counters 0, card byte-exact PASS. NOT correct: PB-23 flight snapshot (road quilt; card canary FAIL)."
The cause lead is the title's run-ahead (completion signals after the card ran, frame origin/flip are
clock ticks at throttle level 0).

Why it is not fixed by "the card reads its copy, not the region" (design 2.5): the draws do read the
copy. The copy itself was filled by the card reading the region at execution. A title write to a ring
slot between submit and execution reaches the earlier flight's destination, which is PB-18's exact
must-fail ("record, pause, reuse ring, resume; earlier destination holds later bytes").

Consequence for the design: the design gates mode P on the run-ahead hold (correctly) but then lets
mode S take the same live read through L0, and its own M20 would fail on stage 2. Since the pool's
payoff (design section 6) says the ring copy is already ~0 and the win is guards/asking/compare, L0
direct is not needed for the win.

Smallest fix: under `VICTORY_PLACE_POOL`, runs inside the pool take the submit-time CPU copy (the
snapshot path that exists today), or L0 direct only with `VICTORY_L0_EPOCH_CLASS=1` plus a positive
declaration that the source is immutable, which nothing in tree has. State in the design that mode S
without L0 is the PB-18-safe stage 2. Label: **I_Lim** (scheduling/implementation; the hold or a
snapshot removes it, never H_Lim).

Named must-fail test: `contract_pb18_20_mode_s_pool_run_holds_the_submission_epoch`. Hold the queue,
write the source pool page after `submit` returns, release the queue, read the destination: it must
hold the bytes at submit. Today's L0 fails it; a CPU copy passes.

### P0-2. Give-back cannot restore a placeholder with the call the design names, and the region cannot be both one allocation and a placeholder

Design text: 2.4 step 3: "VirtualFree(piece, MEM_RELEASE | MEM_PRESERVE_PLACEHOLDER) restores a
placeholder part." Then "Map the piece's pages as views (old path, map())". 2.3: on alias, unmap or
remap "GIVE BACK the whole pool (2.4), then the old path maps views".

CODE, every piece of that mechanism needs a placeholder that the design's region is not:
- `crates/victory-hle/src/modules/xmem.rs:2430-2451` (`show`): views are mapped with
  `MapViewOfFile3(..., base, ..., MEM_REPLACE_PLACEHOLDER, ...)`. `MEM_REPLACE_PLACEHOLDER` replaces a
  placeholder at that address; it does not map a view at a chosen address over arbitrary memory.
- `crates/victory-hle/src/modules/xmem.rs:2417-2426` (`split`): "Cuts [base, base + len) out of the
  placeholder it is in (which fails harmlessly when the range is the whole placeholder)", comment
  "SAFETY: acts only on a placeholder".
- `crates/victory-hle/src/modules/xmem/lowprivate.rs:303-304`: the existing give-back frees the run with
  `MEM_RELEASE | MEM_PRESERVE_PLACEHOLDER`. It works only because the run was made by replacing a
  placeholder piece (`lowprivate.rs:417-427`, `MEM_REPLACE_PLACEHOLDER`).
- The design's region is made at 2.1 step 1 with `MEM_RESERVE | MEM_COMMIT | MEM_WRITE_WATCH`, which is
  a plain private allocation: no `MEM_RESERVE_PLACEHOLDER`. Windows refuses `MEM_PRESERVE_PLACEHOLDER`
  on a range that is not a placeholder region, and `MEM_RELEASE` with a size smaller than the whole
  allocation is refused for a private allocation. So step 3 fails (error 87 class), the reservation
  never becomes a placeholder, `show` cannot map the views, and the give-back stops half way with the
  heap dropped and the region still private.

Why this is a P0 and not a detail: PB-2's refusal is the design's only answer to alias coherence, and
PB-11 fail-closed requires "the old path exactly as it was" after every refusal. Both hang on this
call. A failed give-back leaves a 174 MiB private region at the title's addresses, no heap, and (per
2.4) an RO guard that a title store never stops faulting on: `came_back` gives the change up to
`change_done`'s 1 s (`crates/victory-gpu/src/watch.rs:6799-6818`), then the store goes to the title as a
real access violation. That is a crash or a lost write, not a fail-closed path.

The design is also internally inconsistent: 2.3 says give back the WHOLE pool, 2.4 says "per piece".
Per piece cannot work at all (a sub-range of a private allocation cannot be freed); whole pool works
only by a different sequence.

Smallest fix (state it in 2.4 and test it): drop the heap and wait the flights, then
`VirtualFree(whole, MEM_RELEASE)`, then re-reserve the same base and size as a placeholder
(`VirtualAlloc2(base, size, MEM_RESERVE | MEM_RESERVE_PLACEHOLDER, PAGE_NOACCESS, same 2 MiB-aligned
base)`), then split per piece and `MapViewOfFile3` views. Say that the per-piece loop is bookkeeping
after a whole-region restore, and that while the region is released a concurrent allocation of ours could
take the address (guard it under PHYSICAL and the allocator switches). Label: **I_Lim** (host API and
our bookkeeping).

Named must-fail test: `contract_pb6_16_give_back_returns_the_region_to_a_placeholder`. Force one alias
on a pool page, run give-back, then assert: every pool piece probes as a placeholder (`VirtualQuery`
state reserve, region the piece, no commit), `private_whole` is false, a view is at each mapped address,
and a title store into the former pool address succeeds. It must fail with the design's per-piece free.

---

## P1 findings (must answer before stage 2)

### P1-1. DirectStorage bytes are lost across the give-back window; the design copies `back`'s hole and widens it to 174 MiB

- `crates/victory-hle/src/modules/xmem/lowprivate.rs:288-295` (`back`): the `PAGES_AT` entries are
  removed, then the pages are copied out. `back` never takes the GATE (`lowprivate.rs:136-142`); only
  `make` takes it for writing (`:399-412`) and the DirectStorage paths hold it shared
  (`xmem.rs:1260`, `xmem.rs:1326`).
- `crates/victory-hle/src/modules/xmem.rs:1258-1269` (`write_physical`) writes to the section when
  `PAGES_AT` no longer names the page, so a storage write that starts after the removal writes the
  section, and the copy-out that follows overwrites it from the private copy. The storage bytes are
  gone and the copy-out's older bytes are the only home.
- The design's 2.3 only promises the gate for the copy-IN ("a copy-in waits at most BUSY_MS for the
  gate"), and 2.4 lists no gate at all. Give-back is the design's normal path on alias, so this is not
  a corner.

Rule: PB-12 ("a write to a held page loses no bytes; a storage pre-write lands before the notice").
Test: `contract_pb12_14_a_storage_write_during_give_back_is_not_lost` (start a page-window or
`write_physical` into a pool page, begin give-back, end the write, then assert both the section and
the restored view hold the storage bytes). Smallest fix: take the GATE write lock across the copy-out
and move the `PAGES_AT` removal after it. Label: I_Lim (an existing hole in the pattern the design
copies; today's window is a 1 to 100 MB run, the design's is the whole pool, and on the hot path).

### P1-2. The whole pool is committed at reserve, so unmapped pool pages do not fault (WT-A3, a GUARANTEE), and a title store there is destroyed by the next copy-in

- Design SILENT item 5 admits the first half and treats it as "counted".
- WT-A3 is a GUARANTEE ("a write to memory never committed, decommitted, released or unmapped raises
  an access violation"); WT-A1 is a GUARANTEE about writable memory. A committed-at-reserve region
  changes what the title can observe for the whole life of the pool, not only in a give-back window.
- Second half, data: design 2.3 copies in from the section on a new mapping ("if committed, copy its
  64 KiB from the section window"). A store the title made to an address in the pool before it was
  mapped (possible here, impossible on the console) is overwritten, so the title keeps a value that
  silently disappears. On the console the same store would have faulted, so a conforming title never
  does it, but the design cannot use that both ways: the deviation is the licence for the loss.

Rules: WT-A3, MEM-A6, PB-12. Tests: `contract_wt_03_a_write_into_an_unmapped_pool_page_faults` and
`contract_pb12_13_a_title_store_into_a_hole_survives_the_copy_in`. Smallest fix: either a sign-off
(PB "SILENT rules changing title-visible behaviour need sign-off", and this one is a GUARANTEE, not
SILENT), or NOACCESS the not-yet-mapped pieces, which the open heap forbids, so the sign-off is the
honest route, with the stage-1 read census as its evidence. Label: I_Lim (NOACCESS is forbidden by
the heap, error 87, MEASURED in inplace.rs:14-36); not H_Lim, a per-piece give-back before the map
removes it at cost.

### P1-3. "Give back first, then let the old path handle it" is not wired for the two calls the title uses (protect and free)

- MEM.md A10: the title's `VirtualProtect` is not hooked at all ("GAP / ASSUMED"). The design's refusal
  list and 2.2 say an unexpected protect or release gives back first. There is no hook to do it: the
  call goes to the host and, while the heap is open, the host returns 87 (inplace.rs:33-36). The
  design's give-back never runs, and the title sees a failed protect the console would accept.
- `crates/victory-hle/src/modules/xmem.rs:2698-2718` (`title_virtual_free`) is hooked but today
  REFUSES a release or decommit of a private run (returns 0, sets ERROR_INVALID_PARAMETER). The design
  must replace that with give-back plus the host call, and it names no such change in stage 2's file
  list. The title does free and rebuild spare buffers (PROJECT.md, open problem 2), and the pool is
  exactly such a buffer.
- 2.2 also relies on the split/coalesce interception; that exists for `lowprivate` runs via
  `lowprivate::refuses_free` (`xmem.rs:2702`), which is keyed on `Physical::private`. The pool is not
  in that map, so both hooks must learn the pool book or the coalesce path reaches the host and fails.

Rules: MEM-A5, MEM-A8, MEM-A10, WT-A1, PB-11. Tests:
`contract_mem_10_a_protect_on_a_pool_piece_gives_back_first` and
`contract_mem_09_a_release_of_the_pool_gives_back_then_frees`. Label: I_Lim.

### P1-4. The one-home book must be consulted on every path, and the design names only some; each miss is two homes or a stale copy

Paths that today branch on `physical.private`, `lowprivate::any()` or the GATE, and must learn the pool
book:
- `xmem.rs:1610-1624` (the `same` fast path and `clear` before the split), `:1626-1631` (`map_kept`),
  `:1646-1653` (`make`).
- `xmem.rs:1869` and `:1897-1905` (`map_alias` / `clear_for_aliases`, the page-mapping copy), `:2032-2036`
  (`scatter`), `:1974` (the side-by-side scatter path).
- `xmem.rs:1260-1269` (`write_physical`), `:1326-1334` (`page_window`), `:1139-1150`
  (`XMemFreePhysicalPages`, no notification at all today).
- `xmem.rs:166-175` and `:200-210` (split and commit shapes).
The design's M12 lumps all refusals into one suite and M23 gives one positive control. The CONDUCTOR
rule is a control per feared blind spot: one aliased page proves the alias counter, not the free path
and not the scatter path. Named test per path: `contract_pb2_12_<path>_of_a_pool_page_gives_back`
(map, map_kept, scatter, map_alias source, map_alias target, DS by page, free). Label: I_Lim
(completeness).

### P1-5. The alias rate is not "rare"; our own code comment names the streaming path that makes it common, and the design contradicts itself on whether give-back may be hot

- `crates/victory-hle/src/modules/xmem.rs:1488-1496`, the tree's own account of the title's streaming
  thread: "A page took up to four calls (unmap, split, map, commit), twice: the title maps a page into
  its pool and then has the GPU map it into its tiled heap." A GPU page-mapping copy FROM a pool page
  is the `clear_for_aliases` source case (`xmem.rs:1902-1904`, `lowprivate.rs:240-245`), i.e. give-back
  by the design's own rule.
- Counter-evidence, be fair: MAX-LOWPRIVATE-1.md section 6, run 20261130-135943, "5 runs made private
  (47/100/10/1/27 MB, all copied=0), 0 fall-backs (alias answer: none in that run)". One run, and the
  note itself says "the title's pool for tiled heaps is not known to be in this range".
- The design's 2.3 gives back the WHOLE pool per alias, and drops the single whole-pool heap, so ONE
  alias costs 174 MiB of views, a re-reserve (P0-2), and a fresh heap open (~50 ms one-time each time).
  The design's own stage 3 says "Do NOT build whole-pool give-back as the hot path if it fires every
  frame", but stage 2 as written builds exactly that before any count says it is cold.

Rule: PB-2/PB-11 (the refusal is the contract-safe answer; the cost is the question). Test:
`contract_pb3_12_a_tiled_heap_page_mapping_copy_from_the_pool_gives_back_the_pool` plus the stage-1
counter, and a stage-2 gate that says "stage 2 only if stage 1 shows alias rate near zero; else
per-piece coherence first". Label: U_Lim (rate unmeasured in our build) plus I_Lim (granularity).

### P1-6. The write-watch probe proves the watch answers, not that it names a far-end write after a reset

- `crates/victory-gpu/src/inplace.rs:776-799`: the probe asks once with flags 0 over room for 64 pages
  and distinguishes Pages(0) / Many / Refused. It says nothing about a write at offset 0xa8 M after the
  refresh's resets, and nothing about partial tracking when the kernel's tracking budget is short.
- The design's P2 positive control ("one GetWriteWatch walk per flush names a page written between two
  flushes") does not say where. `watch/lowprivate.rs:1-17` already documents that a refused asking is
  read as "not write-watched" and that the cost itself is real at 477 us per 100 MB.

Rule: PB-22 (must-fail: a between-flush write lost). Test:
`contract_pb22_a_far_end_pool_write_is_named_after_reset`: write one 4 KiB page at the pool's last
MiB, ask the whole region with reset, then again with reset after a second far-end write, and assert
each write is named. Label: U_Lim (whole-pool scale).

---

## P2 findings (notes)

- P2-1. The design's bound is wrong, in the safe direction. A title store during give-back waits in
  `came_back` through `again_after_change` / `change_done`, whose cap is 1 s
  (`watch.rs:6799-6818`), not `change_over`'s 2 ms (`watch.rs:6785-6796`). 27 MiB of copy-out at
  memory speed is 2 to 3 ms, well inside 1 s, so M17 needs no chunking for the time bound; the real
  bound is that after 1 s the store becomes the title's access violation. Say that.
- P2-2. "One walk per flush" needs `VICTORY_ASK_FLUSH=1` (default "0",
  `crates/victory-gpu/src/watch.rs:1049`, `:970`, `:965-968`). Without it, `coalesce_by_res` does not
  run and each copy asks. The design's asking saving (0.5 to 1.5 ms GUESS) is conditional on that
  switch; name it.
- P2-3. MEM-A17 may be no deviation at all. Cache mode is fixed at RESERVE (MEM-A8); the ring's WC bit
  (0x400) arrives on the PIECE protect in the design's account, which the console would silently keep
  at the reservation's mode. Read the reservation's protect from `note_protection`'s line
  (`xmem.rs:311-326`) and say whether the reservation asked WC. If it did not, "cached where WC asked"
  is contract-correct and the SILENT label can go; if it did, the deviation is real and mode P pays
  the per-draw cost (THEIRS 1.7x).
- P2-4. 2.3 (whole pool) against 2.4 (per piece) is not only a cost question. After any partial
  give-back, the RANGES and RUNS notes must split, or `by_allocation` sees a view inside the noted
  reservation and refuses every asking that touches it (`watch/lowprivate.rs:291-295`, `:313-316`),
  and the copy goes whole: that is the measured 3.1 GB/frame regression (MAX-LOWPRIVATE-1 section 6).
- P2-5. Keying: use the Arc-held `Slice` (as `lowprivate::Run` does, `lowprivate.rs:116-119`), not
  the section handle; inplace already documents handle-number reuse (`inplace.rs:410-417`).
  `XMemFreePhysicalPages` drops the page-table entry (`xmem.rs:1139-1150`), so `runs()` can no longer
  find a freed page: the pool book must hold its own Slice to copy out (MEM-A21 is SILENT, so keeping
  the copy is the console-safe answer; it must still be copyable).
- P2-6. `VICTORY_PLACE_POOL=1` with `VICTORY_LOW_PRIVATE_WATCH=1` is unguarded. If the pool reuses
  `title_memory_low_private` for its RANGES note, `lowprivate::inside` is true and `make` would try to
  put a second private allocation inside the pool region (host failure, or two homes). Make the two
  mutually exclusive by construction and count the refusal.
- P2-7. Reusing the placement heap for L0 changes lifetime, not the snapshot. The `L0Dma` owns and
  drops the heap on let-go (`shadow.rs:1412-1420`, `:1804-1812`), so the placement book would hold a
  dropped heap. Either L0 borrows without owning, or the pool drops its heap entry at let-go; say
  which. The 5 s let-go wait (`shadow.rs:1771`) runs under PHYSICAL before the change starts, so a
  title mapping call can block that long; add it to the cost table.
- P2-8. The design says the pool is "~6 composite runs"; the measured layout is five runs
  (47/100/10/1/27 MB, MAX-LOWPRIVATE-1 section 6). Not material, but stage 1 should print the real
  piece list rather than a guessed count.

---

## Answers to the lens A questions

**1. PB-1/2/3 backing identity and sharing.** The private region can keep one home per page, but only
if every shower is intercepted. The design covers the title's mapping calls, scatters and page-mapping
copies by name, and the code has the hooks (`xmem.rs:1618-1624`, `:1897-1905`, `:2032-2036`). It misses
the calls in P1-3 (`VirtualProtect` unhooked, `VirtualFree` refusing) and P1-4 (free path). It also
cannot survive its own give-back (P0-2), which is the answer to the one data-loss case it does name.
The concrete data-loss path the design misses is P1-1 (storage write during give-back) and P1-2
(store into a not-yet-mapped piece destroyed by copy-in). Test: `contract_pb2_12_map_and_free_of_a_pool_page_gives_back`
plus P1-1/P1-2's tests.

**2. PB-12 / WT-A14 give-back.** A title store during give-back is not lost by the existing
mechanism: RO protect, `came_back`, re-make after the views are there (`lowprivate.rs:288-304`,
`watch.rs:6833-6849`). A storage write can be lost (P1-1). The 27 MiB copy-out fits the real 1 s
bound (P2-1), so chunking is not required; the design's cited 2 ms is the wrong bound. M17 should be
restated against 1 s and the fallback (the store becomes a real access violation).

**3. PB-18 / PB-23 flight snapshot.** Mode S is a snapshot only for the CPU copy made in `prepare` at
submit. It is not for L0 direct (P0-1, CODE at `send.rs:942` and `shadow.rs:1019-1028`, MEASURED run
070512). Reusing the placement heap for L0 does not itself change the snapshot; it changes lifetime
(P2-7), and it inherits P0-1 unchanged.

**4. PB-10 lease and PB-9 lock order.** The going-back note exists and `prepare_rw` skips it
(`watch/lowprivate.rs:89-106`, `watch.rs:850-852`), and `back` takes PHYSICAL only, with the flight
let-go before the change (`lowprivate.rs:272-275`), so no landing lock is held while waiting. That part
is right. What is missing is the 5 s let-go wait under PHYSICAL in the cost model (P2-7) and the fact
that the give-back cannot complete at all as specified (P0-2).

**5. PB-17 piece split bookkeeping.** The split call already returns the base without a host call
(`xmem.rs:167-174`), and the coalesce/split free is already a no-op success for private runs
(`xmem.rs:2712-2714`), so the shapes are covered for `lowprivate` and must be extended to the pool
book (P1-3, P1-4). The shapes that still reach the host today are a release or decommit of a piece
(refused, not given back) and any protect (no hook). The design's "error 87" observation is right but
the fix it states ("give back first") is not wired.

**6. MEM-A14 unmap/remap retains bytes.** The copy-out into the section does retain what a remap shows,
provided copy-out runs before the region is released (P0-2, the sequence) and provided the section page
is committed (copy_page's `committed` check is for copy-in only; copy-out always copies,
`lowprivate.rs:184-209`). Pages that were never mapped have no home beyond the pool region and are lost
on release; on the console a title cannot legitimately have written them (WT-A3), so this is only the
P1-2 deviation. Test: `contract_mem_14_unmap_remap_shows_the_given_back_bytes`.

---

## Limitations, labelled

- **I_Lim**: give-back cannot be per piece; whole-region release plus re-reserve is required (P0-2).
  A different sequence removes it at a cost (the address is briefly free).
- **I_Lim**: mode S's L0 direct read at execution. The hold, a per-flight snapshot, or CPU copies
  remove it; the tree already has `VICTORY_L0_EPOCH_CLASS` for the declaration route (P0-1).
- **I_Lim**: the storage write during give-back can be excluded by the GATE (P1-1).
- **I_Lim**: the two hooks the design assumes (protect, free) are missing, not impossible (P1-3).
- **I_Lim**: the alias-rate granularity (whole pool against per piece) is a design choice (P1-5).
- **U_Lim**: the alias rate in our build, the whole-pool watch's per-page fidelity, the title's
  run-ahead depth. None is proven impossible; stage 1 and the PACE count decide.
- **H_Lim**, kept honestly: a heap span must lie in one allocation (PB-6, MEASURED). The design's
  answer (one committed region) is right; the cost is that it cannot also be a placeholder (P0-2).
  GPU DMA writes bypass the CPU dirty bit (PB-13, MEASURED): unchanged, declared landings plus compare.
  CPU reads of card memory crawl: unchanged, the pool is PC memory.

## What I tried and could not break

- Guards: private committed memory is not a view (`watch.rs:4679-4713`), so the refresh arms no RO on
  the pool and the "guards gone" claim holds; nothing calls `VirtualProtect` on pool blocks (landings
  at `land.rs:727-754` choose `beside` only for view addresses, `inplace.rs:672-702`, and the pool has
  none), so no error 87 from our own path.
- Landings into pool pieces: `inplace::beside` returns None for private memory, so `land.rs` writes at
  the title's own address, coherent with the pool copy. `watch::landing` only opens guarded blocks
  (`watch.rs:6471-6500`), and pool blocks are not guarded.
- The one-home check at map time (`lowprivate.rs:385-395`) is complete for title views because SHOWN
  records every view, long views included (`xmem.rs:907-947`), with no view-count cut (the MANY_VIEWS
  cut is in the guards' book, not SHOWN).
- The watch probe fails closed, and the epoch classifier already exists (off), so P0-1 has a tree fix.

## Handback

Note: `W\RING-POOL-HOST-REFUTE-A.md` (this file).
P0: (1) mode S L0 direct is not the PB-18 snapshot (`send.rs:942`, `shadow.rs:1019-1028`; MEASURED
070512); (2) give-back cannot restore a placeholder as specified (`lowprivate.rs:303-304`,
`xmem.rs:2417-2451`, `MEM_PRESERVE_PLACEHOLDER` needs a placeholder region).
P1: (1) storage write lost across give-back; (2) WT-A3 unmapped pool pages and the copy-in loss;
(3) protect/free hooks missing; (4) entry-point coverage per path; (5) alias rate and whole-pool
granularity (contradicts stage 3's own rule); (6) far-end watch positive control.
Verdict: BUILD THE COUNT ONLY; stage 2 blocked on P0-1 and P0-2.
Nothing was built, run or pushed.