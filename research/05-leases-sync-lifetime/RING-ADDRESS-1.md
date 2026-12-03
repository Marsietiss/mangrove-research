# RING-ADDRESS-1: where the ladder's L0 address and the ring book's ring come from (diagnosis only)
Worktree build-done-ladder 6117bef5e; run 20261203-000734 (log, ANSI stripped). Sources: code graph skipped (worktree
read direct, 2 files + shadow.rs, graph snapshot may lag); kit graph used (1 query); notes via grep (WORKBOARD:2902,2912);
Exa not used (not expected). Labels: CODE file:line / MEASURED log / GUESS.

## 1. The two addresses are NOT in the same domain by construction (CODE) - probably no alias needed to explain it
- (b) Ring book: crates/victory-hle/src/ringhook.rs:35-37,166-168 reads three TITLE globals (image+0x75df138 = ring start
  u64, +0x75df1d0 = length u32, +0x75df1cc = chunk size) with ReadProcessMemory; take/give-back bases are the title's
  chunk-node pointers (ringhook.rs:NODE_BASE 0x10). So every ring-book address is a TITLE VA. MEASURED: 0x3da40000,
  0x1b00000, 0x20000 (ladder line, log 1476).
- (a) Ladder: host/send.rs:837-842 calls ladder::run_laid(from, len) for each copy.l0_runs entry; l0_runs are pushed in
  send.rs:646-647 / 784 as (a, b-a) where (a,b) are the dirty ranges = OFFSETS IN THE SHADOW COPY (shadow.rs:8398
  'offsets in the copy'; l0_run_allowed compares from against l0.off, the span's offset in the copy, shadow.rs:1136-1141,
  1650-1653). run_laid (ladder.rs:277-286) stores that offset unchanged. It is NOT shadow.start + a, NOT the host mirror
  (card_data()), NOT a GPU VA. So the ladder keys copy OFFSETS against title VAs: every offset is below every base
  (smallest base ~0x3da40000) -> 'address below every base' for all 586,671, whatever the real relation.
- MEASURED context: L0 opened on exactly 1 copy, heap 28,311,552 B = 0x1b00000 = ring length (log 1489). The copy table
  has 0x3da40000+0xae00000 (traffic, log 2447) i.e. a copy whose start equals the ring-globals start (GUESS: the ring is the
  head of that copy, l0.off = 0; not shown: the log does not print which copy owns the heap, nor l0.off).
- The census '0xd7c0000 +27 MB gpu-ro' (build-copy-census copycensus.rs:76,181) is memclass::reservation_of(title VA): a
  TITLE reservation base. Same size as the ring, different VA from 0x3da40000: two title mappings of one size, or two rings
  (U_Lim). Kit: XMemMapPhysicalPages ([kit-ref:e9704767]) maps physical pages at
  title-chosen VAs, so one physical allocation at two VAs is allowed by the kit (own words; not shown for this ring).
- No log line in this run names 0xd7c0000 or the heap's copy start (grep: none), so the alias is UNPROVEN either way.

## 2. Fixed offset? Proof needed (U_Lim until done)
- Offset hypothesis H1: ladder recorded value = l0.off + k; title VA = shadow.start + l0.off + k. Test: start+off must
  equal ring start (0x3da40000) -> then the 'alias' is just the offset/VA mix-up and chunk layout is the ring's own.
- H2 (census alias): 0xd7c0000 and 0x3da40000 map the same physical pages. Proof = either (i) a mapping record (xmem
  lowprivate / XMemMapPhysicalPages call log: same physical handle + offsets for both VAs) or (ii) a byte compare of the
  two ranges at offsets 0, 0x20000, last chunk (+ a store-then-read through one view seen in the other), with chunk
  stride 0x20000 identical. Same size alone proves nothing.

## 3. Smallest change (count-only, I_Lim)
- send.rs:840 pass the title VA: run_laid(shadow.start + a, len) (add a pub(crate) Shadow::title_start() beside card_data
  at shadow.rs:8455; check the offset base: 'start' is page-based, see shadow.rs:196-209). H1 needs no alias map.
- If H1 fails, a Joiner-side map: translate only through a PROVEN record {from_base, to_base, len} filled from the real
  mapping call; none proven -> Miss::Unknown (new variant next to ladder.rs:561 names), never a guess.
- Must-fail tests (ladder.rs tests): (1) run at VA inside the ring = chunk found; (2) run at an offset-valued address
  (e.g. 0xd7c0000 with no mapping record) stays UNKNOWN, not judged; (3) run in an unrelated range (inside no record)
  stays UNKNOWN; (4) run crossing the record end stays UNKNOWN. PB-18 (zero-copy.md, W\build-substrate-wire\docs\contracts)
  not re-read here (file not opened: GUESS that it says an address claim names its mapping); a SILENT-or-not check
  is left to the builder.
- Add before judging: one log line at open: copy start, len, l0.off, span_len, bias; first 3 run_laid addresses; ring
  globals. That alone answers H1 in the next run.

## 4. Slow-path cost (CODE; no measurement of the split)
- slow_before (ringhook.rs:~190): HookTimer (2 Instant::now), thread-local push x2. No book mutex, no allocation after warm-up.
- slow_after: pops, then ONE ReadProcessMemory of 12 B (ringbook.rs:139-150; a kernel call) when state != 0, then
  ringbook::allocator_state (ringbook.rs:492-515) -> with_book = global Mutex<Option<Book>> (ringbook.rs:318-324) +
  states.contains + binary search + observe_top; top_spans.push bounded by MAX_TOP_SPANS 32. The same mutex serves take,
  give-back, writer, ladder joins: contention across title threads is the GUESS for the cost; the syscall (~0.5/call) is
  the other candidate. UNKNOWN which; the log has only the sum.
- Smallest fix keeping 'never faults': keep the safe read, drop the per-call lock. Per-thread buffer (thread_local Vec,
  cap ~256) of (state, top, left); flush into the book under ONE lock when full or at the next tell (take/give/writer
  already lock). Batch loses no information (observe_top is order-sensitive per state: keep arrival order in the
  buffer) but its seq stamp (asking) must be read at push time, not flush. First add two counters (read ns vs book ns)
  so the next run shows which half it was.
