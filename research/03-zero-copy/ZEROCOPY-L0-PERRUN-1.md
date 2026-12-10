# ZEROCOPY-L0-PERRUN-1: open the L0 heap on one private GPU-RO run (design, contract map, must-fail)

Stage S2 of the zero-copy substrate wire. Base `max/substrate-wire` head `5afef8ef9`
(procotos-art's L0/WC/asking fixes, check clean). Design only; no code yet. Labels:
KIT = console guarantee (GDKX 10.0.26100.9661), MEASURED = our run/code/WARP,
THEIRS = procotos-art (@procotos-art [foxhound #413](https://github.com/readmet3xt-lab/foxhound/issues/413), unverified here), CODE = read in tree.

## The problem (MEASURED, NICK-FIXES-1)

`xmem::lowprivate::make` replaces a placeholder sub-range with a NEW private
allocation (`VirtualAlloc2 MEM_RESERVE|MEM_COMMIT|MEM_REPLACE_PLACEHOLDER|MEM_WRITE_WATCH`)
per `XMemMapPhysicalPages` call. The 174 MiB Card buffer is the last three commits
(27 MiB GPU-RO at 0xb10000, 47 MiB at 0x2610000, 100 MiB at 0x5510000): contiguous
in address, THREE separate allocations. `OpenExistingHeapFromAddress1` requires the
span to lie in ONE allocation: WARP test `warp_opens_a_heap_over_two_adjacent_private_runs`
= REFUSED 0x80070057. `private_whole` = false over two runs (one VirtualQuery does not
merge allocations). So `try_open_low_l0_dma(start=0xb10000, len=182452224)` refuses
regardless of the gate. Generalizing `private_whole` is pointless (the host refuses).

## The fix (one heap on the largest eligible private run inside the buffer)

Only GPU-RO runs of a shader-writable (`allow_uav`) buffer ever go direct
(`l0_run_allowed`, procotos-art's hardened gate). The 27 MiB GPU-RO run is ONE allocation
>= 16 MiB. Opening the heap on that run captures exactly the direct traffic procotos-art
measured (3.2 MB / 130 runs per frame, THEIRS). No substrate rewrite; the substrate
lifecycle (make/back/clear/refuses_free) is untouched.

### Code facts (CODE, head 5afef8ef9)

- `shadow.rs:1087 try_open_low_l0_dma(start, len, allow_uav)`: gate `low_l0_dma() &&
  len >= L0_DMA_MIN(16MiB) && start < (1<<32)`; `allow_uav && !buffer_has_gpu_ro` -> None;
  `prepare_for_l0_dma(start, len)`; `place_part(device, start, len)` -> Ok(Placed{heap,
  buffer, bias}) or Err. Whole-buffer only today.
- `shadow.rs:1037 L0Dma { slot: Mutex<Option<L0Slot>>, gone: AtomicBool, bias: u64,
  allow_uav: bool }`. bias = start - aligned_start (64 KiB page alignment, place_part).
- `shadow.rs:7495 card_l0_dma() -> Option<(ID3D12Resource, u64)>` returns (buffer, bias).
- `host/send.rs:520`: `CopyBufferRegion(&shadow.buffer, a, &l0, bias + a, n)` for each
  `(a, n)` in `copy.l0_runs` (a = offset in the copy/buffer).
- `shadow.rs:7520 card_l0_dma_allows(from, to)` -> `l0_run_allowed(has_heap, allow_uav,
  changes_only, send_changed, written, gpu_ro, from, to, self.len)`; gpu_ro =
  `allow_uav && range_is_gpu_readonly(self.start, from, to)`.
- `shadow.rs:1138 l0_run_allowed`: `has_heap && !changes_only && !send_changed &&
  (gpu_ro || (!allow_uav && !written)) && from < to && to <= len`.
- `shadow.rs:1198 l0_dma_let_go(at, len)`: marks gone for every shadow whose BUFFER
  range [start, start+len) overlaps [at, at+len), waits flights, takes the heaps.
- `watch/lowprivate.rs:34 RUNS: RwLock<BTreeMap<usize, usize>>` (base -> len), noted by
  `title_memory_low_private_run(at, len, true)` on make, removed on back/let_go. One run
  = one allocation (one VirtualAlloc2 per make). No public query yet.
- `memclass.rs:248 pieces(address, len) -> Vec<(u64, u64, usize)>` (at, len, class),
  GPU_RO = 1, UNKNOWN = 0; covers the range whole, cutting where class changes.
- `inplace.rs:120 place_part(device, start, len)`: aligns start down to 64 KiB, rounds
  end up, `private_whole(at, bytes)` gate, `OpenExistingHeapFromAddress1`, bias = start - at.

### The change (all under VICTORY_LOW_L0_DMA; off = byte-identical)

1. `watch::lowprivate::runs_in(at: u64, len: u64) -> Vec<(u64, u64)>`: RUNS read,
   the noted private runs intersected with [at, at+len). Empty when none.
2. `try_open_low_l0_dma`: whole-buffer `place_part` first (unchanged). On Err, the
   per-run fallback:
   - `runs = runs_in(start, len)`.
   - RO spans: `allow_uav` -> `pieces(start, len)` filtered to GPU_RO; else the whole
     buffer (a non-UAV buffer's unwritten runs go direct).
   - candidates = intersections of each run with each RO span, len >= L0_DMA_MIN.
   - pick the LARGEST candidate (max direct coverage; one heap per buffer).
   - `prepare_for_l0_dma(cand_start, cand_len)`; `place_part(cand_start, cand_len)`.
   - Ok -> `L0Dma { off: cand_start - start, span_len: cand_len, bias: placed.bias, .. }`.
   - Err / no candidate -> None (copy path, fail-closed).
   - Whole-buffer Ok -> `off = 0, span_len = len` (byte-identical to today).
   - TIE-BREAK: first-max (lowest address) among equal-largest candidates; log the chosen
     run base (REFUTE B P2-11).
2a. `prepare_rw` SKIPS SUBSTRATE RUNS (REFUTE A P1-1, CONFIRMED): `back()` promotes a run
   to PAGE_READONLY (xmem/lowprivate.rs:283) BEFORE copy-out (289) and VirtualFree (299);
   that RO guard is what makes a title write fault so `came_back` (watch.rs:6534) waits
   for the remap instead of writing into memory about to disappear. `prepare_for_l0_dma`
   (watch.rs:781/815) restoring RW on that run mid-back REMOVES the guard => a concurrent
   title store is lost (no fault, came_back never waits, copy-out already read the page).
   FIX: in `prepare_rw`, skip committed private pages inside a noted RUNS entry
   (`lowprivate::run_covering(at)`, a RUNS read = leaf lock, no new order). procotos-art's
   stale-RO case is non-substrate (guarded VIEW) memory, so this keeps his fix and removes
   the hazard. A candidate run mid-back stays RO => private_whole refuses => fail-closed.
   Re-scope the existing `prepare_for_l0_dma_restores_a_stale_read_only_private_page` to a
   NON-run page. Must-fail T8: a run forced RO (as back does), prepare over it, the page
   must STILL be RO (fault intact).
3. `L0Dma`: add `off: u64` (heap span start - buffer start) and `span_len: u64`.
4. SOURCE OFFSET (REFUTE B P0-1, CORRECTED): the placed resource's byte 0 is title
   address `aligned(cand_start)`. A copy run at buffer offset `a` is title `start + a`.
   Source offset = `(start + a) - aligned(cand_start)` = `bias + a - off` (NOT
   `bias + off + a`, which is 2*off too high; the measured Card buffer has off=0 so the
   bug hides there, but the code must be right for off != 0). One pure helper used by
   the production call site AND the test:
   `pub(crate) fn l0_source_offset(bias: u64, off: u64, a: usize) -> u64 { bias + a as u64 - off }`
   (`a >= off` is the containment gate's guarantee, so no underflow). `card_l0_dma()`
   returns `(buffer, bias, off)`; `host/send.rs:525` CHANGES to
   `CopyBufferRegion(&shadow.buffer, a, &l0, l0_source_offset(bias, off, a), n)` (its
   SAFETY comment too). Do NOT fold `bias - off` into a u64 bias (underflows: bias 0,
   off 16 MiB). The design's earlier "send.rs UNCHANGED" claim was FALSE.
5. `l0_run_allowed`: add `off: u64, span_len: u64` params; containment
   `(from as u64) >= off && (to as u64) <= off + span_len` alongside `to <= len`.
   `card_l0_dma_allows` passes `l0.off, l0.span_len`. Pure fn, testable. Containment
   guarantees `a >= off`, so step 4's source offset is non-negative.
6. `l0_dma_let_go` WAIT FIXED (REFUTE A P0-2, CONFIRMED by MAX: landed_ticket() =
   FINISHED - bury_lag, host.rs:773; target = STARTED + queued; FINISHED <= STARTED so the
   wait needs bury_lag MORE completions (16 here, 64 default) than the call. The mapping
   thread holds PHYSICAL (xmem.rs:933) and is often the only submitter => target never
   met => 5 s timeout => retire => back()'s VirtualFree fails 87 => the title's map call
   FAILS; otherwise a ~1 s stall with PHYSICAL held blocks every title XMem call. Latent
   today (L0 opens 0), S2 makes it reachable on the Card buffer). FIX: do NOT use
   landed_ticket() in this synchronous title-blocking wait. Sequence:
   (a) mark gone (no new direct run);
   (b) wait the IN-LAYOUT counter (step 6a) to 0, so every prepare that recorded l0_runs
       has finished record (its flights are now counted in STARTED/queued);
   (c) sample target = STARTED + queued; wait `submissions().1 >= target` (FINISHED, all
       current flights done), NOT landed_ticket;
   (d) take the slots. Keep `retire` as the 5 s timeout fallback, and STATE that a
   timed-out let-go fails the title's mapping call (it does, by design). The conservative
   buffer-overlap superset (any run of the buffer going back drops the heap) is unchanged.
   Must-fail T7: a factored pure `let_go_target` / stub wait that FAILS if it subtracts
   bury_lag; a let-go with no concurrent submitter returns without the 5 s timeout and
   without back()'s free failing. A/B: no "the card did not finish" error at a Card remap.
6a. IN-LAYOUT COUNTER (REFUTE A P0-2 + P1-2): a global `L0_IN_LAYOUT: AtomicU64` (or a
   drop-guard on the submission's l0_runs) incremented when `send::prepare` stores
   non-empty l0_runs for a copy (send.rs:407/423), decremented after `Own::record`
   processes them (send.rs:520) OR when the prepared submission is dropped without record
   (a guard, so an abandoned layout cannot leak the count). let_go step (b) waits for 0.
   RECORD NEVER SILENTLY SKIPS (P1-2): if the slot is None at record but l0_runs is
   non-empty, fall back to the CPU side for those runs (re-queue the dirty ranges through
   the pair path) or count a refusal; never skip with copied_any=true and bytes unsent
   (the stretch class: a title store that never reaches the card). Debug-assert l0_runs
   non-empty => slot present (or the fallback ran). Must-fail T9: take the slot between
   prepare and record; require the bytes sent another way or a counted refusal, never a
   silent skip.
7. Stats/log: `L0_OPENED[1] += span_len` (bytes actually opened); the open log line adds
   `off`, `span_len`, whole-buffer vs per-run, and the chosen run base (first-max
   tie-break). `L0_DMA_STATS` unchanged. Fallback counters (REFUTE B P2-5): tried / no
   candidate / wrong run / host refused / opened. Let-go timeout counter (P0-2).

### Why not the substrate rewrite (one allocation per buffer)

procotos-art's substrate commits inside ONE private reservation (one allocation); ours replaces
placeholders per call. Making ours one allocation would touch make/back/clear/decommit/
refuses_free and the placeholder-coalesce no-op: a substrate lifecycle rewrite holding
memory, needing its own design + refute + review + card test. The per-run heap is a
creation-time fallback in victory-gpu only, switch-gated, fail-closed, and captures the
same direct traffic (only GPU-RO runs go direct on the allow_uav Card buffer). The
rewrite stays parked; revisit only if a non-UAV multi-run buffer needs whole coverage.

## Contract map (rule -> what the design does -> kept/SILENT/unproven + test)

- PB-5 (outer span / inner resource, MEASURED place_part): the heap span expands to the
  containing 64 KiB pages of the RUN span; the exact bytes keep their offset via
  bias + off. KEPT. T3 (byte-exact readback).
- PB-11 (L0 only 32-bit reservation, >= 16 MiB): span start < 4 GiB (inherited from the
  buffer gate), span len >= L0_DMA_MIN. KEPT. T1 (16 MiB run opens; a 15 MiB candidate
  is not tried).
- PB-12 / LD-A1, CP-A25 (GPU-RO gate), AMENDED (REFUTE B P1-5, add PB-12a): GPU-RO is
  NECESSARY, NOT SUFFICIENT. A direct run must be GPU-RO AND lie inside the opened heap
  span [off, off+span_len]. Refusing a GPU-RO run OUTSIDE the span is NOT a violation
  (it goes as pairs, copy path). The must-fail becomes "a GPU-RO run INSIDE the opened
  span is refused -> fail" (and "a run outside the span goes direct -> fail"). KEPT. T2.
  Amend ZEROCOPY-PB-CONTRACT.md PB-12 to match (its old text "a GPU-RO run is refused ->
  fail" contradicts containment).
- PB-6, PB-7 / CP-A25, SY-3 (lifetime, fence authority): let_go unchanged (conservative
  buffer overlap); gone flag stops new direct runs; flights wait before the heap drops;
  a submission already laid out keeps its recorded runs. KEPT. T5.
- PB-9 / MEM-A14 (fail-closed): no candidate, host refusal, a run going back to views
  between candidate pick and place_part (private_whole refuses) -> copy path. KEPT. T1
  refusal half + existing private_whole tests.
- MEM-A16 (one truth per page): direct copy reads the title's own bytes; GPU-RO means
  shaders cannot write it (KIT MEM class), the write watch finds the CPU stores. No
  second home, no alias (runs_in returns only noted private runs, 0 aliases by the
  substrate's make rule). KEPT. T3.
- AL-1, AL-3 (aliased pages stay views): untouched; the substrate never makes an aliased
  page private. KEPT (substrate tests).
- WT-A1 (GUARANTEE): no new fault path; prepare_for_l0_dma restores RW on committed
  PRIVATE regions only (nick-fixes, already tested). SILENT on the per-run fallback
  itself (it adds no title-visible fault). No sign-off needed beyond the substrate's.
- DS-1 / MEM-7 (DirectStorage, write tracking): unchanged; the heap is read-only source
  for CopyBufferRegion, landings still declared (PB-19). KEPT.

## Must-fail tests (WARP card tests + pure gate tests; no game run; REFUTE B hardened)

- T1 `warp_opens_a_heap_over_one_private_run_when_the_whole_buffer_refuses`: two adjacent
  private MEM_WRITE_WATCH runs (16 MiB + 16 MiB, one reservation noted), whole-buffer
  place_part REFUSED; the fallback opens on one run; L0_OPENED bytes = the span.
  MUST FAIL without the fallback. SWITCH: `low_l0_dma()` is a process OnceLock; add
  `#[cfg(test)] thread_local! L0_IN_TEST: Cell<Option<bool>>` consulted by it (the
  ASK_FLUSH_IN_TEST pattern), set/reset in T1 (REFUTE B P1-2). POSITIVE CONTROL ALREADY
  EXISTS and passes: WARP placeholder-replaced run
  `inplace::tests::warp_low_private_memory_opens_in_place_and_stays_watched`
  (inplace.rs:1830-1949, asserted, in check.py inplace 12/0) + RTX 5080 plain
  VirtualAlloc2 MEM_WRITE_WATCH 20/20 64 MiB parts + whole (ZEROCOPY-PRIVATE-CARD row 1.1,
  MEASURED). RESIDUAL driver risk: 5080 + MEM_REPLACE_PLACEHOLDER is WARP-only, unmeasured
  on the card; settled by the A/B (L0_OPENED > 0) or one card test, not by T1.
- T2 `l0_run_allowed_refuses_a_run_outside_the_opened_span`: pure gate, gpu_ro=true,
  allow_uav=true, off=16MiB, span_len=16MiB, **len=48MiB** (so the "past" run is a real
  containment test, not already refused by to<=len; REFUTE B P2-1). Run [0,4096)
  (before) and [32MiB,32MiB+4096) (past) refuse; a run inside passes. MUST FAIL if
  containment dropped. POSITIVE CONTROL: off=0, span_len=len.
- T3 `warp_direct_copy_from_a_sub_span_heap_is_byte_exact` (REFUTE B P1-1, the P0-1
  must-fail): a 32 MiB buffer whose GPU-RO span is the SECOND 16 MiB run (**off=16MiB**,
  non-zero). Fill EVERY byte of the WHOLE buffer with a per-byte distinct pattern
  (`(offset as u32)` or `offset * 0x9E37_79B9`). Drive the PRODUCTION helper
  `l0_source_offset` (or card_l0_dma), CopyBufferRegion a multi-page run inside the span,
  read back dest, compare EVERY byte against `title[start+a ..]`. MUST FAIL on any wrong
  off/bias/page-bias (the broken `bias+off+a` reads one off past the run). A dirty-page
  count is NOT byte equality (watch21/uffd lesson).
- T4 positive control (whole-buffer, REFUTE B P2-2): compare the OLD rule and the NEW
  rule (off=0, span_len=len) over an exhaustive (from,to,len) set, assert EQUALITY (not
  just "existing tests unchanged"). Plus a single-allocation buffer >=16 MiB opens with
  off=0, span_len=len.
- T5 PIN (not a must-fail, REFUTE B P2-3) `let_go_drops_a_sub_span_heap_before_views`:
  the run holding the heap goes back to views; gone set, slot taken, no error 87. Pins
  the conservative superset rule (it cannot miss: buffer overlap ⊇ heap-span overlap).
- T6 PIN the race restore (REFUTE B P1-4): after a heap stands on a run, back()'s
  VirtualFree fails 87 and the restore path keeps the run private (bytes intact). Assert
  the restore runs (the error branch already restores; pin it).
- T7 MUST FAIL (REFUTE A P0-2) `let_go_target_does_not_subtract_bury_lag`: a factored pure
  target / stub wait. A let-go with NO concurrent submitter returns WITHOUT the 5 s
  timeout and WITHOUT back()'s free failing. FAILS if the wait uses landed_ticket
  (FINISHED - bury_lag) instead of FINISHED >= STARTED+queued + in-layout==0.
- T8 MUST FAIL (REFUTE A P1-1) `prepare_for_l0_dma_leaves_a_substrate_run_read_only`: a
  run forced RO (as back does), prepare over it, the page STILL RO (the fault came_back
  relies on is intact). FAILS if prepare_rw touches RUNS pages. The existing
  restores_a_stale_read_only_private_page is re-scoped to a NON-run page (both cannot pass
  if prepare touches runs).
- T9 MUST FAIL (REFUTE A P1-2) `record_never_silently_skips_l0_runs`: take the slot between
  prepare and record; the bytes go through the pair path (CPU fallback) or a counted
  refusal, NEVER a silent skip with copied_any=true. FAILS if record skips on slot=None.
- T10 MUST FAIL + positive control (REFUTE A P1-3) `write_watch_still_names_pages_after_a_heap_open`:
  on WARP AND the card test, after the heap opens on a write-watched run, a CPU store to a
  page is NAMED by the asking (GetWriteWatch with reset); a GPU CopyBufferRegion write to
  the run names NOTHING (the existing card finding). FAILS if the watch goes silent after
  the open (the dangerous stale-geometry case). If the real driver refuses the watch after
  open, the fallback must refuse the direct path for that buffer (fail closed) and the A/B
  logs the watch result for the opened run. This is the half T1 does NOT prove.
- DIAGNOSTICS MUST ASSERT (REFUTE B P2-4): `private_whole_over_two_adjacent_private_runs`
  (inplace.rs:1544) and `warp_opens_a_heap_over_two_adjacent_private_runs` (1589) today
  PRINT spans / ACCEPTS-REFUSES; make both ASSERT, or a host change silently flips the
  premise.
- FALLBACK COUNTERS (REFUTE B P2-5): count "fallback tried / no candidate / wrong run /
  host refused / opened", so a 0 is distinguishable from switch-off / too-small / no
  GPU-RO piece / fragmented RO span. Log the chosen run base (tie-break below).

## When this fires and what it is worth (REFUTE B P1-3, in ms not MiB)

PRECONDITION: `RUNS` is populated only by `xmem::lowprivate::make`, i.e. only with
`VICTORY_LOW_PRIVATE_WATCH=1` (default 0, judged PARKED at a MEASURED 3.7 ms/frame asking
cost; FIX 3 `VICTORY_ASK_FLUSH=1` is the unmeasured attempt to cut that). With the
substrate off, `runs_in` is empty, the fallback never runs, the Card buffer is views not
private, and S2 changes NOTHING on any build that ships today. A run against the default
build shows L0_OPENED=0 and proves nothing.

S2-ONLY PRIZE: GUESS 1 to 3 ms of a ~60 ms frame (the SEND_OWN 2.37->0.93 + card_mem
2.60->1.15 share of procotos-art's paired A/B, THEIRS). NOT the +18.5% FPS (16.50->19.55): that
is procotos-art's THREE fixes together (L0 + WC_BAR + asking coalescing), THEIRS, unmeasured here.
The refr 15.4->11.25 share contains the asking coalescing, not S2.

THE A/B THAT CAN SEE S2: substrate + ASK_FLUSH on, with and without `LOW_L0_DMA`, reading
the frame line `L0_DMA per frame ... MB in ... runs` + `L0_OPENED` (host.rs:7465-7475).
The staged exp-substrate-on/off-shop pair measures the WHOLE zero-copy stack vs the fox
baseline; to isolate S2's share, a third arm (substrate+ASK_FLUSH+WC_BAR, L0_DMA=0) is
the honest control. The headline +18.5% is a stack claim, not S2's.

## Cost (REFUTE B P2-6/7/8, in ms)

Creation-time only (CODE: callers are buffer-creation shadow.rs:9633, send prepare
send.rs:407, record 520; nothing per-frame). One extra VirtualQuery walk + at most one
extra place_part per large buffer that fails the whole-buffer open (the Card buffer once;
how many buffers hit it is unknown, count it). OPEN COST: MEASURED 5080 14-17 ms per
64 MiB open alternating with closes, 2.8-4.5 ms back-to-back; THEIRS 4070 SUPER
0.15-0.19 ms/MiB => 27 MiB GUESS 4-6 ms, ONCE at first use UNDER the BUFFERS write lock
(shadow.rs:9564) = a short load-time stall for every buffer lookup. Per-run gate: two
extra u64 compares per run per frame. RAM (REFUTE A P2-4 CORRECTED): today NOTHING is
locked on the Card buffer (the whole-buffer open is REFUSED), so S2 ADDS 27 MiB of
locked/committed pages, it does NOT "remove 174". Opening already-written pages adds ~0 MB
working set when resident (MEASURED card row 1.1; +5 MB only for 638 small parts). The
extra place_part is per buffer CREATION of every multi-run candidate, not once per
process. ONE-TIME SPIKE: opening marks EVERY page of the
span written to the write watch once (MEASURED card row 3), so the first asking after the
open names and sends the whole 27 MiB span once (direct for the GPU-RO run). The A/B sees
a one-time 27 MiB spike in L0_DMA_STATS. Do NOT ResetWriteWatch the span to hide it (that
drops the title's real dirty bits).

## What could break it (for the refuters)

- Does OpenExistingHeapFromAddress1 actually open on a single MEM_WRITE_WATCH private
  allocation on WARP AND on the RTX 5080 driver? T1 positive control answers WARP; the
  5080 is the A/B (L0_OPENED > 0). If the driver refuses write-watched memory, the
  fallback fails closed (copy path), no loss, but no L0 gain.
- runs_in accuracy: RUNS noted on make, removed on back/let_go. A run going back to
  views between the pick and place_part -> private_whole refuses -> fail-closed. A run
  NOT noted (substrate off) -> runs_in empty -> no fallback (the original single-VirtualAlloc
  L0 path still works via the whole-buffer open).
- bias + off arithmetic: u64, spans < 4 GiB, no overflow. The send path source offset
  must equal (start + a) - aligned(cand_start); T3 pins it.
- One heap per SHADOW (not per title range, REFUTE B P2-12): overlapping registrations
  open overlapping heaps (the card test says they open, row 1.1 note); only RAM doubles,
  not correctness. Count opens. A second GPU-RO run >=16 MiB in the same buffer is not
  opened (its runs go as pairs); the Card buffer has one such run. More heaps = later.
- let_go conservative drop: a DIFFERENT run of the same buffer going back to views drops
  the heap too (gone). Safe (fail-closed), slightly eager. The Card buffer's runs never
  fall back (0 aliases), so this does not fire in the measured case.
- THE OPEN/LET-GO RACE (REFUTE B P1-4, ACCEPTED pre-existing, NOT a substrate change):
  try_open runs under the BUFFERS WRITE lock BEFORE the shadow is published
  (shadow.rs:9564/9580/9582); l0_dma_let_go scans only PUBLISHED shadows (1213). So a
  back() between runs_in and place_part finds no heap, VirtualFree fails 87, back()
  RESTORES the run private (bytes intact, lowprivate.rs:298-324), the title's remap is
  skipped and retried on the next mapping change. The lock fix (mapping lock around
  runs_in+place_part) is ABBA-FORBIDDEN: call site holds BUFFERS(write), back holds the
  mapping lock and takes BUFFERS(read) (1208); order is PHYSICAL->BUFFERS(read), so
  BUFFERS(write)->PHYSICAL is the cycle. ACCEPT the pre-existing "could not be let go"
  outcome, ADD a counter/log so the A/B sees it, PIN the restore (T6). This shape exists
  today for whole-buffer heaps; S2 makes heaps reachable under the substrate.
- TIE-BREAK (REFUTE B P2-11): "largest candidate" with max_by_key ties go to the LAST
  (highest address). Specify FIRST-max (lowest address) for determinism, and LOG the
  chosen run base so A/B runs are comparable (the title's layout can change across runs).
- NON-UAV multi-run (REFUTE B P2-9): "a non-UAV buffer's unwritten runs go direct" is
  true only INSIDE the one opened run; a non-UAV multi-run buffer captures at most its
  largest run, the rest still copy. Unmeasured.
- ROUND-UP (REFUTE B P2-10): place_part rounds up to 64 KiB, so a GPU-RO span ending
  mid-page can round into the NEXT run and private_whole refuses (fail-closed, no gain).
  The measured span is a whole run, so it does not fire.
- 64 KiB ask tail (watch21-tail, THEIRS): a rounded GetWriteWatch over free tail pages
  past a run's logical end refuses 87; our asking fail-closes to copy (None), no loss.
  The exact-query retry while holding the Asking lock is a FOLLOW-UP, not S2.

## The RUNS to RO-guard window: a Preparing lease (procotos-art's proper port, THEIRS)

procotos-art (@procotos-art, relayed 2026-12-02) clarified the "clever first-draw exception" is
native/Prologue, NOT Mangrove, and NOT an excuse for the RUNS->RO-guard uncovered window
(S2-BUILD-1 residual). The native bounded FIRST-USE contract (THEIRS, ideas only,
re-implement behind our switch, never copy):
1. Retain/pin the exact backing.
2. Permit the unchanged-epoch fast path during ONE fenced flight.
3. Reject dirty refreshes until that flight completes.
4. Materialize only resources actually consumed by the first draw.
5. Keep a stable GPU-accessible alias while separately protecting guest access.

THE PROPER PORT for our residual (procotos-art's words): "a Preparing lease acquired BEFORE
dropping RUNS, then promoted to the flight lease once the guard is installed."

Our window (CODE, xmem/lowprivate.rs back()): let_go (272) -> changing_ranges remap guard
(275) -> DROP RUNS note (277, title_memory_low_private_run false) -> unmapping (278) ->
RO guard VirtualProtect (283) -> copy-out (289) -> VirtualFree (299). Between 277 and 283
(and through the free) the run is private but NOT in RUNS, so run_covering is false and a
concurrent prepare_rw restores RW, removing the RO guard came_back relies on => a lost
title store (the stretch class).

FIX (the Preparing lease, minimal, our shape):
- A GPU-side lease set (watch/lowprivate.rs), e.g. `PREPARING: RwLock<BTreeMap<usize,usize>>`,
  with `title_memory_low_private_preparing(at, len, held: bool)`.
- back() acquires the Preparing lease BEFORE dropping RUNS (before 277), so run_covering
  is continuously true across the drop. `run_covering(at)` = in RUNS OR in PREPARING.
  prepare_rw therefore skips the run throughout the window (it never removes the guard).
- Once the RO guard is installed (283), the guard + changing_ranges provide the FLIGHT
  protection (came_back waits); the lease is "promoted" (kept) until the free completes.
- Release the lease AFTER VirtualFree succeeds (299+) AND in the restore path (free failed,
  300-324, where RUNS is re-noted at 320). No leak on either branch.
- The asking path is unchanged: RUNS is still dropped at 277 (the GPU stops asking the
  going-away run); PREPARING is consulted ONLY by run_covering/prepare_rw, not by
  by_allocation. So no asking-behavior change, no stale-RANGES test flakiness.
- This is a substrate note-ordering fix (small), NOT a substrate rewrite; it completes the
  design's P1-1 answer. The full native first-use contract (points 1-5: pin, one fenced
  flight, reject dirty refreshes, materialize-only-consumed, stable alias) is a BROADER
  mechanism, a FOLLOW-UP design if measurement calls for it; S2 ports only the Preparing
  lease that closes this window.

Must-fail T8 EXTENDED: a run mid-back (RUNS dropped, PREPARING held, RO guard installed)
stays RO through prepare_rw; the lease is released after the free and after a restore; a
concurrent title store during the window still faults (came_back waits), never lost.
POSITIVE CONTROL: a non-run stale-RO private page is still restored (procotos-art's case).
Contract: PB-6/PB-9 (lifetime, fail-closed) + a new PB-22 (the Preparing lease covers the
RUNS-drop to guard-install window; prepare_rw MUST NOT remove a going-back run's guard).

## Native evidence (THEIRS, prologue-speed-run-sanitized-20261202.zip, ideas only)

Read from `ref/prologue-speed-run-20261202/.../research/`. Independently confirms the
single-allocation rule and the per-run direction; never copied, re-implemented behind
our switch.

- `prison/harness/cpu-perf/watch21.md`: "Two adjacent watched reservations = error 87;
  querying each half recovered both pairs." Wine rule: "The rounded query must be
  entirely inside one view with VPROT_WRITEWATCH. Two adjacent flagged views still
  aren't one." => GetWriteWatch AND heap-open both require ONE allocation. Our
  `by_allocation` already asks per run (watch/lowprivate.rs:195), validated. The per-run
  heap (S2) is the same rule on the D3D side.
- watch21.md: retrofitting MEM_COMMIT|MEM_WRITE_WATCH on an ordinary private allocation
  returns the same pointer but does NOT enable tracking; must reserve with it. Our
  substrate reserves with MEM_WRITE_WATCH (make's VirtualAlloc2). KEPT.
- watch21-tail.patch: a 64 KiB-rounded ask over free tail pages past the logical end
  refuses (error 87); retry the exact query while holding the Asking lock. Our asking
  fail-closes to copy on refusal (None), no loss; the tail retry is a FOLLOW-UP, not S2.
- `cpu-perf/uffd/README.md`: a write through an unregistered alias is invisible at the
  registered VA; "CPU PTE tracking is per mapping; it does not report GPU DMA." =>
  PB-19 (declared landings) and PB-20 (aliased pages stay views) confirmed.
- `direct-vulkan-first-draw.md`: native import = VK_EXT_external_memory_host /
  VkImportMemoryHostPointerInfoEXT, 4096-byte pointer alignment on RTX 2070 SUPER, both
  memfd and anonymous 64 KiB passed; NOT D3D OpenExistingHeap. Our D3D route is the
  Wine/Mangrove translation (PHYSICAL_BACKING_IDENTITY.md). The 64 KiB page rule is ours;
  native's 4096 alignment is a different device/route, not a contradiction.
- `overlap/RESULTS.md`: a late frame gap held 17.6 ms blocked on the write-watch guards
  mutex + 5.058 ms "asking the write watch" + 22.064 ms copy-refresh. The substrate
  (kernel asking, no guards) attacks the guards-mutex wait; FIX 3 attacks the asking
  walk count; S2 + WC_BAR attack the copy-refresh / SEND_OWN cost.

## Refute A P2 answers (folded)

- P2-2 (PB-14 GPU-RO keep): the placeholder-coalesce no-op KEEPS the run's GPU-RO record
  (xmem.rs:2678-2682, NICK-FIXES-1), it does NOT clear it. The per-run RO spans DEPEND on
  that keep. PB-14's "clearing GPU-RO on coalesce" text is procotos-art's whole-reservation shape;
  OUR no-op keeps the record because the run still stands. Do NOT "fix to match PB-14" by
  clearing it: that would empty the RO spans and the gate would refuse everything (safe,
  no gain). Amend PB-14 to say the record is kept while the run stands.
- P2-3 (no re-open after let_go): `gone` is never cleared and the slot never refilled, so
  after the FIRST remap of the Card buffer's run the buffer has no direct path for the
  rest of the process. The A/B's L0_DMA_STATS goes to zero after the first level change;
  that is NOT a regression to chase. A second shadow for the same buffer (a stale rebuild)
  can open a second heap on the same run while the old slot stands; a remap then fails as
  P0-2 (now fixed). Re-open after let-go is a FOLLOW-UP, not S2.
- P2-5 (DirectStorage vs GPU-RO): the gate trusts the declared GPU-RO class against EVERY
  writer including DirectStorage/transfer. KIT: PAGE_GRAPHICS_READONLY is "read-only on
  the GPU" ([kit-ref:0c95a724], [kit-ref:2ab7229e]) = the console contract that
  shaders AND the GPU cannot write it. RELIED ON (KIT), named here. PB-10/PB-19 handle
  declared CPU/landing writes. If the title ever GPU-writes a range it declared GPU-RO,
  the console would fault and we would not; that is a title contract violation, not ours.
  A did not survey the title for it (stated, unproven).

## Refute verdicts (both independent, deepseek flash, different lenses)

- REFUTE A (contract + data loss): BUILD WITH CHANGES. P0-1 offset (confirms B), P0-2
  let_go wait, P1-1 prepare RO guard, P1-2 silent skip, P1-3 write-watch-after-open. Could
  not break: containment (whole-run classification, no partial direct), conservative
  let-go superset, GPU-RO class (KIT), no new lock order (prepare/place_part take neither
  VIEWS nor GUARDS; RUNS is a leaf; only PHYSICAL, which no landing takes).
- REFUTE B (cost, evidence, tests): BUILD WITH CHANGES. P0-1 offset (same), P1-1 T3, P1-2
  T1 switch + positive control exists, P1-3 value conditional, P1-4 race, P1-5 PB-12.
- BOTH P0s answered above with named must-fail tests (T3/T7 offset+wait, T8 prepare, T9
  record, T10 watch). The design is now BUILD WITH CHANGES answered; the built diff gets
  an INDEPENDENT review (CONDUCTOR step 6) before any run, and MAX reads it.

## Verdict sought (original)

BUILD WITH CHANGES / BUILD THE COUNT ONLY / DO NOT BUILD, P0/P1/P2 with the concrete
sequence and the smallest fix, what you tried and could not break. Two independent
refutes: (A) contract + data loss, (B) cost, evidence, can the tests fail.