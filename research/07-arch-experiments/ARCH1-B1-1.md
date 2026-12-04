# ARCH1-B1: section-backed heap imports (finish of the partial work)

Worktree `build-arch1`, branch `exp/arch1-canonical`,
base `56ccff1a4` (ARCH1-FIX-5). User authorized 2026-12-03 22:5x. This finishes the
previous agent's uncommitted partial work (backup `patches-uncommitted\arch1-b1-codex-partial-2239\`).

## The measured problem (run 20261203-221730, FIX-5)

With `VICTORY_ARCH1_DIRECT=1`, 21.2 MB/frame of hot whole-sends (170 runs) were still
copied, logged `ARCH1 SKIPPED ... no opened heap`. All 129 hot card copies live in title
memory that is a MAPPED VIEW of a section (refusal class `REFUSED_NP_MAPPED`). The private
import `OpenExistingHeapFromAddress` only takes private committed memory, so it cannot
reach a mapped view. Label: I_Lim (the private-address API cannot import a view; a
different API can).

## The mechanism (B1)

Import those section-backed copies with `ID3D12Device3::OpenExistingHeapFromFileMapping`
on the TITLE's section handle (`inplace::open_section(device, handle, by_view=false)`).
`by_view=false` is required: a view above 4 GiB is refused (E_INVALIDARG) and the hot
addresses are ~0x9_0494_0000. One heap per section, cached in the `L0_HEAPS` registry
(`sections: arch1_section::Cache`), one placed buffer over the whole section; a run's
source is `Source { handle, offset }` where offset is the copy's byte offset in the
section. All views of one section resolve to the SAME handle and offset = one physical
backing shared by every view (physical identity, the user's substrate invariant).

The admitted run feeds the EXISTING ARCH-1 direct path: `prepare()` lays it out as an
l0_run with a `SectionRun` source; the deferred list and the prompt list both
`CopyBufferRegion(shadow.buffer, a, source.buffer(), source.offset, n)`. The CPU upload
half (mirror -> upload copy + upload DMA) is replaced by one GPU read of title memory.
The title -> CPU mirror refresh is KEPT (the landing's "before" baseline; ARCH-1.md B3).

### Switches (off = byte-identical to 56ccff1a4)

- `VICTORY_ARCH1_SECTION=1` + `VICTORY_ARCH1_SECTION_ONLY=first|0x<addr>` = stage 1, ONE
  representative section (first eligible, or the section covering the anchor address).
  The selector latches for the run; after that section closes no new one is picked.
- `VICTORY_ARCH1_SECTION=all` = every eligible section.
- Needs `VICTORY_ARCH1_DIRECT=1` + `VICTORY_LOW_L0_DMA=1` (the existing ARCH-1 gate).
- OFF: `enabled()` false; xmem keeps the old single SEC_RESERVE section per allocation;
  the remapping/freeing hooks return a no-op guard; the registry's private vec is the
  old L0_HEAPS. Verified the xmem OFF path reproduces the old CreateFileMappingW exactly.

### Section creation (xmem `XMemAllocatePhysicalPages`, only when enabled)

The title asks for a multi-GiB pool in one call. B1 bounds each import: split the
allocation into 256 MiB sections (`per = (256<<20)/PAGE`), each created SEC_COMMIT (the
heap import needs committed pages), with the original SEC_RESERVE fallback if commit is
refused (then `arch1_committed=false` and the section is refused for import, counted
`reserved`). The title's contiguous page numbers are unchanged; the page table maps
page -> (section, index%per). The existing mapping code already makes "one view per run
of consecutive slices of one section" (xmem.rs:1679, 1747), so a view spanning two
sections maps as two views; a card copy spanning a boundary is `Cover::Scattered` and
keeps the counted copy fallback. On any early return the `sections` Vec drops, closing
the handles (no leak). `Section::lean`/`commit_shown` short-circuit when arch1_committed.

### Retirement (FIX-5 reused, section side)

`L0_HEAPS` now holds `private: Vec<L0HeapReg>` and `sections: Cache`. The FIX-5 layout +
fence-VALUE wait is extracted to `shadow::l0_wait_for_release(until)` (behavior-preserving:
`let_go_reached = finished >= target`, so `wait_prompt` is the same wait), shared by
`l0_dma_let_go` (private) and `arch1_section::retire` (sections).

Before any title free/unmap of a section view:
- `XMemFreePhysicalPages` computes the freed pages' section spans and calls
  `arch1_section_freeing(spans)`; the remap paths (`XMemMapPhysicalPages`, `map_kept`,
  `map_alias`, `map_aliases`, `scatter`, `free_guarded_unwatched`) call
  `arch1_section_remapping(ranges)` which resolves the touched views' section spans.
- `remapping`/`freeing` take the `REMAPPING` write lock (a change holds it through the OS
  mapping calls; layout uses `try_read` and falls back to the copy, never blocks), then
  `retire`: mark `heap.retiring` FIRST under the registry lock (no new GPU ref after the
  mark; `resolve` refuses a retiring heap), wait the fence VALUE (bounded 5 s). On timeout
  the heap is KEPT standing, the free/unmap fails BLOCKED + counted + warned
  (`arch1_free_record(false,true)`, `fence_timeouts`), never closed under a flight. On
  success the heap is removed (buffer dropped before its heap). A retry re-collects it.
- `section_gone` (from `title_memory_section_gone`, when the last page owner drops) is a
  backstop remove; by then the pages were freed through the retiring path, so no flight
  references the heap.

### GPU consumption verified, not heap creation

`issued(bytes)` is counted WHERE THE COMMAND LIST USES THE RESOURCE: at the
`CopyBufferRegion` record site in the deferred list (`Own::record`) and in `prompt_send`
after `ExecuteCommandLists` accepted the list. `direct_MiB/frame` and `gpu_reads_issued`
on the `ARCH1 SECTION` line are these bytes, not heap opens. The prompt canary
(`VICTORY_L0_PROMPT_CANARY`) samples the staged CPU copy bytes at layout
(`shadow.card_data()[a..b]`, the same span the memcpy job would send) and compares the
GPU destination read back after the prompt fence (`arch1_section::compare`), counting
`canary_samples` / `canary_divergences`. A divergence = the title rewrote the bytes
between the mirror refresh and the GPU read (the L0 epoch trade, PB-23/CP-A25 weaker).

### Read lease: NOT built (I_Lim), unleased reads counted

The PB-23 protect-at-execution read lease is not built in this stage. On PRIVATE heaps
`VirtualProtect` read-only under an open `OpenExistingHeapFromAddress` heap fails error 87
(MEASURED, FIX-4). On SECTION heaps the heap and the title view are DISTINCT mappings:
the test `two_views_share_the_gpu_source_and_canary_catches_stale_bytes` asserts
`VirtualProtect(view, PAGE, PAGE_READONLY)` SUCCEEDS on both title views with the section
heap open. So the error-87 blocker does not apply here; a lease is buildable on section
views (I_Lim: an implementation choice for this experiment, not a hardware limit). The
economics of a lease (stalls) vs the copy are unmeasured (U_Lim). Per the brief, do not
block on it: `unleased_reads` counts every direct section read; `lease_stalls=0 lease_ms=0`.
The canary is the correctness witness for the epoch trade in the meantime.

## Contract map (kit 10.0.26100.9661; rule ids from docs/contracts)

- MEM-1/4/8-11 (views/aliases/pools): KEPT. One heap per section = one physical backing
  shared by all views; a write through any view is the bytes every view shows. Test:
  two views, write via view 2, GPU read via the section heap sees it.
- CP-A25 / PB-23 (epoch): WEAKER (SILENT, experimental, user-authorized). The card reads
  title memory at execution, not at prepare; the canary witnesses divergence. Same trade
  the private ARCH-1 direct path already runs.
- LD-A1 / MEM-7 (put-back): inherited hazard on the landed subset (RING-PUTBACK-1);
  `ub_left` keeps shader writes on the card, the mirror refresh is kept.
- GX (fence lifetime) + MEM (title allocation lifetime): KEPT. FIX-5 fence-VALUE
  confirmation before let-go; let go before any title free/unmap; timeout = blocked +
  counted, never a close under a flight. Tests: retire-before-unmap, timeout keeps heap.
- Title-visible behavior when OFF: byte-identical (no section split, no commit change).

## Tests (shadow group, single-threaded, real card)

1. `two_views_share_the_gpu_source_and_canary_catches_stale_bytes`: two views of one
   section resolve to one GPU buffer; write via view 2, GPU fetch sees it (positive
   control); deliberately rewrite after the reference, the canary MUST flag the stale
   read (must-fail control); VirtualProtect on both views succeeds with the heap open.
2. `retire_through_other_view_blocks_unmap_until_fence_value_arrives`: an incomplete
   fence blocks the unmap (must-fail), the heap is kept standing, a retiring heap refuses
   new admits, a completed fence retires it (retire-before-unmap order).

## RESULTS (measured / built)

- Commit: `4a7a9d50a` on `exp/arch1-canonical` (build-arch1, base 56ccff1a4). Tree clean.
- Two new card tests PASS on the RTX 5080 (shadow group, single-threaded):
  `two_views_share_the_gpu_source_and_canary_catches_stale_bytes`,
  `retire_through_other_view_blocks_unmap_until_fence_value_arrives`.
- check.py gate (QUOTED): `- 22:55 CHECK build-arch1 56ccff1a4+dirty vs base 56ccff1a4:
  hostpoolcount 0/0 (NO TESTS RAN); unified_back 6/0; keep_left 0/0 (NO TESTS RAN);
  shadow 127/0; inplace 15/0; replan 23/0; ladder 0/0 (NO TESTS RAN); smoke 334/0;
  foxcopyup 4/0; cpuonly_count 0/0 (NO TESTS RAN); heap_probe 0/0 (NO TESTS RAN);
  blockcount 0/0 (NO TESTS RAN); readcensus 0/0 (NO TESTS RAN); lowroom 0/0 (NO TESTS RAN);
  inorder 0/0 (NO TESTS RAN); refreshclass 0/0 (NO TESTS RAN); coz 0/0 (NO TESTS RAN);
  arch2 0/0 (NO TESTS RAN); NO NEW FAILURES; log check-logs\20261203-225020-build-arch1.log`
  (shadow 125 -> 127 = the two new tests; the empty groups are flagged NO TESTS RAN, not a pass).
- Release exit 0, 41.9 s, CARGO_INCREMENTAL=0. exe SHA256
  `F58B0810CFA7B6D3EAC800FE51A9036B307C3816EFB4C62E46AC693C652AC54D`, 15022592 B.
  COPIED (verified identical) to `W\arch1-exe\victory.exe` AND
  `W\rel045-dev2-check\cause-s5-arch1\play-coolfox\victory.exe`.
- Recipe `W\tools\bench\recipes\s5c-arch1-6ca32e5f4.json`: arms `b1-one`
  (VICTORY_ARCH1_SECTION=1 + _ONLY=first) and `b1-all` (=all), copied from the FIX-5
  `arch1` arm (BAR + L0_PROMPT + CANARY), commit 4a7a9d50a + exe_sha256 pinned,
  order [b1-one, b1-all, split], expect_lines += "ARCH1 SECTION per frame"
  (+ "ARCH1 SECTION selected" for b1-one).
- Stage 1 pick: `Mode::First` latches the FIRST eligible section at run time (committed,
  one-run cover, aligned, admits a ub_left whole-send run). The run's `ARCH1 SECTION
  selected` line names its handle + first source VA. `_ONLY=0x<addr>` instead picks the
  section covering that address. After the selected section closes, no new one is picked.
- Fallback reasons counted per frame (copied_MiB/frame): unregistered, holes, scattered,
  reserved, alignment, not_selected, open, place, remapping, retiring, class, epoch,
  copy_mode, span.
- Read lease: NOT built, I_Lim (VirtualProtect on the title views succeeds with the
  section heap open; buildable here, economics U_Lim). unleased_reads counted, lease_stalls=0.
- GPU-consumption proof lines: `ARCH1 SECTION per frame: ... direct_MiB/frame=X
  gpu_reads_issued=N ... canary_samples=S canary_divergences=D` (issued counted at the
  CopyBufferRegion site; canary_samples from the actual GPU destination readback), plus
  `ARCH1 SECTION selected` (the imported section) and, on a divergence, the warn
  `ARCH1 SECTION canary divergence: GPU destination differs from the staged CPU copy`.
- No game launched, no push (PRIVATE). Next run is a canary/divergence arm (ms NOT
  creditable); it must show nonzero direct_MiB/frame + canary_samples>0 before any ms
  reading. A canary-off arm gives creditable ms (next step).
