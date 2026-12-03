# ZEROCOPY-L0-PERRUN-1-REFUTE-B

Independent refute, lens B (cost, evidence, can the tests fail). Documents only: no build, no run,
no cargo, no commit, no push, no subagents. Code read at `max/substrate-wire` head `5afef8ef9`
(worktree `build-substrate-wire`). Labels: KIT = console guarantee (GDKX 10.0.26100.9661),
MEASURED = our run/code/WARP, CODE = read in the tree, THEIRS = nick/prior, GUESS = mine.

Sources. graphify-code: the `src-current` graph is from 11-30 21:12 and does not hold this head's
new symbols, so it was used for orientation only and every line below was read in the tree.
graphify-kit: a query for `OpenExistingHeapFromAddress1` returns only generic memory pages. The kit
has no such call: it is a Windows desktop D3D12 API, so KIT is SILENT on the host heap and on
`MEM_WRITE_WATCH`. graphify-notes: found the 4070 SUPER open cost (board 23:09, THEIRS) and the
lowprivate history. Exa NOT connected.

## Verdict: BUILD WITH CHANGES

The premise is measured on the 5080, the path is fail-closed, off is byte-identical, and the code
change is small. But the design has one real arithmetic bug, two tests that cannot fail as written,
and a value claim that is conditional on a parked subsystem and never stated in milliseconds. The
changes are one formula, three tests, one contract rule and one scope paragraph. Nothing here says
do not build; nothing here lets it through as written either.

## P0

### P0-1 The source offset in step 4 is wrong for `off != 0`, and the measured case hides it

The design sets `off = cand_start - start` (>= 0; step 2 and the containment in step 5 both require
that sign) and `bias = placed.bias = cand_start - aligned(cand_start)` (CODE, inplace.rs:120-131).
It then claims `(start + a) - aligned(cand_start) = bias + off + a` (step 4) and has `card_l0_dma`
return `bias + off` so that `send.rs`'s `bias + a` becomes `bias + off + a`.

The algebra in that parenthetical is off by `2 * off`:

    (start + a) - aligned(cand_start)
      = (cand_start - off + a) - aligned(cand_start)
      = bias - off + a

Concrete case, off = 1 MiB, bias = 0 (cand_start 64 KiB aligned): start = 0xb10000,
cand_start = 0xc10000, a = 0x100000 (title byte 0xc10000). The heap-placed buffer's byte 0 is title
0xc10000, so the correct source offset is 0. `bias + off + a` = 0x200000, which reads title
0xd10000. The design's formula reads a page one `off` beyond the run on every direct copy. For
`a >= off` (the gate guarantees it) `bias + (a - off)` is the correct and non-negative expression.

Why this survived the design's own reasoning: in the measured layout the GPU-RO 27 MiB piece is the
Card buffer's FIRST run (`start = 0xb10000`, GPU-RO piece at `0xb10000`, THEIRS, NICK-413-REPLY
line 5-6), so `off = 0` and `bias + off + a` = `bias + a`, which is right. The game A/B would pass
and the bug would not show. The same `off = 0` kills T3 as written (below).

Smallest fix: one pure helper used by the production call site and the test,

    #[inline]
    pub(crate) fn l0_source_offset(bias: u64, off: u64, a: usize) -> u64 {
        bias + a as u64 - off as u64   // a >= off is the containment gate's guarantee
    }

and in `host/send.rs:525` use `l0_source_offset(bias, off, a)` with `L0Dma` returning
`(buffer, bias, off)`. The design's "host/send.rs UNCHANGED" is therefore false: one expression
changes (its SAFETY comment too). Alternatively keep `bias + a` and return `bias as i64 - off as i64`,
which also touches send.rs and must be signed. Do not fold `bias - off` into the `u64` bias: it can
underflow (bias 0, off 16 MiB).

T3 must fail on this exact bug (below), or the bug ships.

## P1

### P1-1 T3 cannot fail on the real arithmetic

Three separate holes:
1. T3 computes `bias + off + a` itself and never calls the code the design changes, so it passes with
   the broken formula above.
2. The measured case has `off = 0`, where `bias + off + a` and `bias + a - off` are indistinguishable.
3. "Fill the title run with a pattern, compare" does not say the pattern differs per page/byte. A
   constant pattern cannot catch a page-sized offset error (the watch21/uffd lesson, THEIRS:
   "A dirty page is not a count of changed bytes, much less a byte-equality proof").

Smallest fix: fill every byte of the WHOLE buffer below the heap span with `(offset as u32)` or
`offset * 0x9E37_79B9` bytes, choose a candidate whose `off` is non-zero (e.g. a 32 MiB buffer whose
GPU-RO span is the SECOND 16 MiB run, so `off = 16 MiB`), drive `l0_source_offset` (the production
helper) or `card_l0_dma()` itself, copy a multi-page run through `CopyBufferRegion`, and compare
EVERY byte against `title[start + a ..]`. That fails on any wrong `off`, bias or page bias.

### P1-2 T1 cannot turn the switch on

`low_l0_dma()` is a process-wide `OnceLock` on `VICTORY_LOW_L0_DMA` (CODE, shadow.rs:1028-1031). A
cargo test cannot set it reliably (parallel tests, one initialization). So T1 either never opens the
heap (it fails WITH the fallback too, so it is not a usable must-fail) or, if it calls an inner
function that skips the switch, it does not exercise the wiring that ships.

Smallest fix: the tree already has the pattern (`ASK_FLUSH_IN_TEST`, NICK-FIXES-1 FIX 3). Add
`#[cfg(test)] thread_local! { static L0_IN_TEST: Cell<Option<bool>> }` consulted by `low_l0_dma()`,
set it in T1, and reset it after. Then T1 is a real must-fail.

Correction to the design's claim that T1 is the assumption's first proof: a positive control already
exists and already passes.
- WARP, placeholder-replaced run (identical to `make`): `inplace::tests::warp_low_private_memory_opens_in_place_and_stays_watched`
  -> `low_private_part` opens a 1 MiB part of a 4 MiB `MEM_WRITE_WATCH` allocation and asserts it
  (CODE, inplace.rs:1830-1949; counted in check.py `inplace 12/0`).
- RTX 5080, plain `VirtualAlloc2 MEM_RESERVE|MEM_COMMIT|MEM_WRITE_WATCH`: ZEROCOPY-PRIVATE-CARD
  row 1.1, "ww" variant, 20 of 20 64 MiB parts and the whole allocation open (MEASURED).
So the assumption is proven on WARP AND on the 5080 for the allocation flags our runs use. The one
unmeasured combination is 5080 + `MEM_REPLACE_PLACEHOLDER` (below).

### P1-3 The value is conditional on a parked subsystem and is never stated in ms

`RUNS` is populated only by `xmem::lowprivate::make` (CODE, lowprivate.rs:446), i.e. only with
`VICTORY_LOW_PRIVATE_WATCH=1`. That switch is default 0 and is judged parked at a MEASURED 3.7
ms/frame asking cost (PROJECT.md "Judged, do not re-run"; NICK-FIXES-1 FIX 3 and `VICTORY_ASK_FLUSH`
are the unmeasured attempt to fix it). With the switch off, `runs_in` is empty, the fallback never
runs, and the 174 MiB Card buffer is not even private (it is views), so S2 changes NOTHING on any
build that ships today.

With the switch on, S2's own share is at most the SEND_OWN/card_mem part of procotos-art's paired A/B
(SEND_OWN 2.37 -> 0.93 ms, card_mem 2.60 -> 1.15 ms, but refr 15.4 -> 11.25 also contains the
asking coalescing, so it is not S2's). GUESS: 1 to 3 ms of a ~60 ms frame, not the +18.5% FPS
(19.55/16.50) that belongs to the three fixes together and is THEIRS, unmeasured here. The design's
Cost section answers in MiB, not ms, which breaks the CONDUCTOR rule "what is the cost in
milliseconds against today's, not megabytes".

Smallest fix: add a "when this fires and what it is worth" paragraph: the precondition
(`LOW_PRIVATE_WATCH=1`, `ASK_FLUSH=1`), the S2-only prize as THEIRS-derived GUESS with its range, and
the A/B pair that can see it: substrate+ASK_FLUSH with and without `LOW_L0_DMA`, reading the
existing frame line `L0_DMA per frame ... MB in ... runs` and `L0_OPENED` (CODE, host.rs:7465-7475).
A run against the default build would show 0 and prove nothing.

### P1-4 A heap open can race a run going back to views, and the lock fix is unavailable

`try_open_low_l0_dma` runs inside `copied_buffer` while the BUFFERS table write lock is held and
BEFORE the shadow is published (CODE, shadow.rs:9564 `let mut map = buffers()`, 9580
`copied_buffer`, 9582 `entry.shadow = Some(...)`). `l0_dma_let_go` only scans published shadows
(`entry.shadow.as_ref()`, shadow.rs:1213), so a `let_go` that runs between `runs_in` and
`place_part` cannot see the heap being opened. Sequence:

1. A: `runs_in` sees run R, `place_part(R)` starts (the open is ms, MEASURED below).
2. B (`xmem::lowprivate::back`): `title_memory_low_private_let_go(R)` scans, finds nothing (A's
   shadow unpublished), then `VirtualFree(R, MEM_RELEASE|MEM_PRESERVE_PLACEHOLDER)`.
3. A's open succeeds; B's `VirtualFree` fails with error 87; `back` restores R and logs "a private
   run could not be let go" (CODE, lowprivate.rs:298-324). The title's remap is skipped (it keeps
   the old page at that VA until another mapping change retries).

This shape exists today for whole-buffer heaps, but under the substrate S2 is what makes heaps exist
at all, so it becomes reachable there. The obvious fix, taking the runtime's mapping lock around
`runs_in`+`place_part`, is an ABBA deadlock and must NOT be done: the call site already holds
BUFFERS write and `back` holds the mapping lock and takes BUFFERS read (shadow.rs:1208). Lock order
is PHYSICAL -> BUFFERS(read); BUFFERS(write) -> PHYSICAL would be the cycle.

Smallest fix: name the window in "What could break it" and accept it as the pre-existing
"could not be let go" outcome (bytes intact, run kept, retried on the next mapping change), ADD a
counter/log for it so the A/B can see it, and add a test that the restore path runs after a heap
stands (the error branch already restores; pin it). If the design instead wants it closed, that is a
substrate change with its own design + refute, which the design says it avoids, so say which.

### P1-5 The contract map breaks PB-12 as written

PB-12's must-fail says "a UAV-writable run goes direct, or a GPU-RO run is refused -> fail"
(ZEROCOPY-PB-CONTRACT.md). S2 deliberately refuses GPU-RO runs outside the opened span. The
design's table says "plus containment" but does not amend the rule, so the contract text and the
design disagree. Smallest fix: amend PB-12 (or add PB-12a): a GPU-RO run is necessary and not
sufficient; it must also lie in the opened heap span; refusing a GPU-RO run outside the span is not
a violation, and the must-fail becomes "a GPU-RO run INSIDE the opened span is refused -> fail".

## P2

1. T2's "past the span" half is only a containment test if the copy length is greater than
   `off + span_len + 4096`. With `len` at or below 32 MiB it already refuses on `to <= len`. State
   `len = 48 MiB`. The "before the span" half is a real must-fail as written.
2. T4 should compare the OLD rule and the NEW rule (`off = 0, span_len = len`) over an exhaustive
   (from, to, len) set and assert equality, not "existing L0 tests unchanged".
3. T5 cannot fail ("it cannot" is in the design's own words). Call it a pin, not a MUST FAIL.
4. The two diagnostics the design cites are not assertions: `private_whole_over_two_adjacent_private_runs`
   prints `spans` (inplace.rs:1544-1545) and `warp_opens_a_heap_over_two_adjacent_private_runs`
   prints ACCEPTS/REFUSES (1589-1605). Make both assert, or a host change silently flips the design's
   premise.
5. Diagnostics for the fallback: count "fallback tried / no candidate / wrong run / host refused /
   opened". With only `L0_OPENED`, a 0 cannot be told apart from switch off, buffer too small, no
   GPU-RO piece, or a fragmented RO span.
6. "RAM held: 27 MiB vs 174 MiB" is pages locked, not new memory: opening pages already written adds
   about 0 MB working set (MEASURED, card test row 1.1; +5 MB only for 638 small parts). Say
   "locked/committed", not "held".
7. Cost the open in ms. MEASURED on the 5080: 14 to 17 ms per 64 MiB open when alternating with
   closes, 2.8 to 4.5 ms back to back; THEIRS (4070 SUPER, board 23:09): 0.15 to 0.19 ms/MiB, so
   27 MiB is GUESS 4 to 6 ms. It happens once, on first use, under the BUFFERS write lock
   (shadow.rs:9564), i.e. a short load-time stall for every buffer lookup. State it.
8. Opening the heap marks EVERY page of the span as written to the write watch, once (MEASURED,
   card test row 3: "pages named by opening the 20 parts alone: all of them"). So the first asking
   after the open will name and send the whole 27 MiB span once (direct for the GPU-RO run). Not a
   correctness issue, but the design's Cost section omits it and the A/B will see a one-time 27 MiB
   spike in `L0_DMA_STATS`. Document it; do NOT `ResetWriteWatch` the span to hide it (that would
   drop the title's real dirty bits).
9. Non-UAV wording: "a non-UAV buffer's unwritten runs go direct" is only true inside the ONE
   opened run. A non-UAV multi-run buffer captures at most its largest run; the rest still copy.
   Say so, and say it is unmeasured.
10. `place_part` rounds up to 64 KiB, so a GPU-RO span that ends mid-page can round into the NEXT
    run and `private_whole` refuses (fail-closed, no gain). Note it; the measured span is a whole
    run so it does not fire.
11. "largest candidate" has no tie-break. RUNS is a BTreeMap and `pieces` is ascending, so iteration
    is deterministic per layout, but with `max_by_key` ties go to the LAST (highest address).
    Specify first-max (lowest address) and log the chosen run base, so A/B runs are comparable.
12. "One heap per buffer" is per Shadow, not per title range: overlapping registrations would open
    overlapping heaps (the card test says they open, row 1.1 note). Count opens; not expected for
    the Card buffer.

## The eight attacks, answered

1. T1 positive control: EXISTS and passes. WARP placeholder run (inplace.rs:1940, asserted, in CI)
   and RTX 5080 plain ww allocation, 20/20 parts + whole (ZEROCOPY-PRIVATE-CARD row 1.1, MEASURED).
   Not a P0 assumption. Not transferable blindly: the 5080 evidence is for a plain `VirtualAlloc2`,
   not a `MEM_REPLACE_PLACEHOLDER` run; the placeholder case is WARP only. That combination is the
   residual driver risk and only a game A/B (`L0_OPENED > 0`) or one card test settles it.
2. T2 is a real must-fail for the "before the span" run, provided the copy length exceeds
   `off + span_len + 4096` for the "past" run (P2-1). `off = 0, span_len = len` reproduces the old
   rule exactly (`from >= 0 && to <= len`), so the positive control holds (P2-2 for a stronger form).
3. T3 is not byte-exact as written and cannot fail on the real formula (P1-1). Fix: per-byte
   distinct pattern, non-zero `off`, full-byte compare, production helper under test. The
   watch21/uffd lesson is exactly that a dirty-page count is not byte equality (THEIRS).
4. Cost: creation-time only is TRUE (CODE: the only callers of `try_open_low_l0_dma`,
   `card_l0_dma_allows`, `card_l0_dma` are the buffer-creation path at shadow.rs:9633, the send
   prepare at send.rs:407, the record at 520). `runs_in` would take RUNS read and allocate one Vec
   per call, once per buffer creation; `pieces` already allocates per gate call today, so S2 adds
   two u64 compares per run per frame, nothing else. How many buffers hit the fallback is unknown
   (P2-5 count it); only buffers with card memory, `allow_uav`, a GPU-RO piece, and multi-run
   (i.e. substrate on) can, and the Card buffer is the known one. RAM: pages locked, 27 vs 174 MiB,
   with about 0 extra working set when resident (P2-6).
5. Coverage: one heap on the 27 MiB run does capture procotos-art's 3.2 MB/130 runs, because procotos-art's heap
   covered the whole buffer but his gate routes only GPU-RO subranges, and the Card buffer's only
   GPU-RO part is the first 27 MiB (THEIRS layout + CODE gate logic). The 10 MiB and 1 MiB GPU-RO
   buffers at 0x10000/0xa10000 are separate buffers below L0_DMA_MIN, so they were never in procotos-art's
   heap either. One such run, not several: the gain claim is not overstated for the measured case.
6. Determinism: deterministic per layout (BTreeMap ascending, Vec ascending); the tie-break is
   unspecified (P2-11). Across runs the title's layout can change, so log the chosen run.
7. Labels: the FPS prize is THEIRS and only in NICK-FIXES-1, not in this design; the 3.2 MB is
   THEIRS; the 5080 heap facts are MEASURED; the two-run refusal is WARP and printed, not asserted;
   the placeholder+5080 combination is unmeasured; the 3.7 ms substrate cost is MEASURED and parked.
   The design never states a prize in ms (P1-3).
8. No substrate rewrite needed: RUNS is noted in `make` before any use (lowprivate.rs:446), removed
   only in `back` which always calls `let_go` first (272), and a read-only `runs_in` closes no
   cycle: the orders in play are PHYSICAL -> RUNS(write) and BUFFERS(write) -> RUNS(read), and no
   path takes BUFFERS or PHYSICAL under RUNS, so RUNS is a leaf. The only substrate-shaped problem
   is the race in P1-4, and its lock fix is forbidden by the existing order.

## What I tried and could not break

- The bias/off arithmetic, apart from P0-1: `a >= off` under containment, spans < 4 GiB, no u64
  overflow, and the aligned heap's extra pages are never read because containment uses
  `[off, off + span_len]`, not the rounded pages.
- `let_go` as a superset: every run removal path is `back`, which calls let_go before VirtualFree,
  and the heap span lies inside one run, so the run's back always overlaps the shadow.
- The claim that the whole-buffer path is byte-identical with off=0: containment degenerates to the
  old rule, and the whole-buffer first attempt is unchanged.
- Multiple shadows over one range: the card test opens overlapping heaps fine, so only RAM doubles,
  not correctness.
- The `one_pass` path: l0_runs are collected with the same gate in `laid_out_with`, and the record
  path has the single `card_l0_dma` call, so one helper covers both.
- The 5080's ability to open on our allocation flags: MEASURED 20/20, not breakable with the
  current evidence.

## What I did not check

- No game run: that OUR substrate's Card buffer really has the GPU-RO piece aligned to the FIRST run
  (the 27 MiB at 0xb10000, off = 0) is THEIRS layout, not measured here.
- 5080 + `MEM_REPLACE_PLACEHOLDER` run: not measured on the card (WARP only).
- How many large buffers hit the fallback (no run), and the substrate + ASK_FLUSH net cost.
- Whether `memclass` has the GPU-RO record at the exact moment of the first buffer creation for
  every buffer (it is recorded at XMemVirtualAlloc, which precedes the map and use, so GUESS yes;
  no test).
- The title's remap retry after a failed "could not be let go" (P1-4); I read the restore path, not
  the caller's retry loop.
- Nothing of the kit could be checked for the host heap API: KIT is SILENT (host API, not a
  console guarantee).