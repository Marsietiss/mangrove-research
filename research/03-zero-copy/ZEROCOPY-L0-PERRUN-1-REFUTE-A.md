# ZEROCOPY-L0-PERRUN-1-REFUTE-A: independent refute, lens A (contract + data loss)

Documents only. No build, no cargo, no game run, no commit, no push. Read code at head
`5afef8ef9` in `build-substrate-wire`; the design `ZEROCOPY-L0-PERRUN-1.md`, the fixes
`NICK-FIXES-1.md`, the contract `ZEROCOPY-PB-CONTRACT.md`, the native evidence under
`ref/prologue-speed-run-20261202/.../research/prison/harness/cpu-perf/` (ideas only, never
copied), and the kit `[kit-dir]` (own words only).

Sources used: `graphify-notes` (notes graph), `graphify-code` (graph at
`docs/graph/src-current/graphify-out/graph.json`), `graphify-kit` (GDKX graph), then code
and kit files by hand at the line ranges the brief named. **Exa is NOT connected this
session**, so no web evidence was taken; the driver side stays WARP/test-harness only.

Labels: KIT = console guarantee (GDKX 10.0.26100.9661), MEASURED = our run or code,
CODE = read in the tree, THEIRS = native prior, unverified here, GUESS = inference.

## VERDICT: BUILD WITH CHANGES

The shape is right and fail-closed in the normal cases (I could not break the
containment, the conservative let-go, or the lock order). But the design as written has
**two P0 defects**, one in its own arithmetic (step 4) and one inherited from
`l0_dma_let_go` that this design is the first to make reachable in a game. Both must be
fixed in the text, with a named must-fail each, before any code. With those fixes and
the P1s answered, S2 is buildable as a count-and-canary stage.

Note on scope: this design is the first that can put an L0 heap on the 174 MiB Card
buffer. The two P0s are both latent in today's whole-buffer path but cannot fire there
because that open is refused (MEASURED, NICK-FIXES-1). Making the per-run open succeed
turns them on.

---

## P0-1 (CODE): step 4's source-offset identity is false; a run inside a span not at the
buffer's first byte reads the wrong title pages

**What the design says.** Step 2 sets `off = cand_start - start` and `bias = placed.bias`
(`= cand_start - align_down(cand_start)`). Step 4 says `card_l0_dma()` returns
`(buffer, bias + off)` and `host/send.rs` becomes
`CopyBufferRegion(dest, a, l0, bias + off + a, n)`, with the parenthetical
`(start + a) - aligned(cand_start) = bias + off + a`.

**That identity is wrong.** CODE: `inplace::place_part` (inplace.rs:120,121,130) computes
`bias = start - at` with `at = start & !(64KiB-1)`, i.e. the placed buffer's byte 0 is the
title address `align_down(start)`. For a heap opened at `cand_start`, byte 0 is
`align_down(cand_start)`. The title address of buffer byte `a` is `start + a`. So

    correct source offset = (start + a) - align_down(cand_start)
                          = (start + a) - (cand_start - bias)
                          = bias + a - off

The design's `bias + off + a` equals the correct value only when `off = 0`
(algebra: `bias+off = 2*cand_start - align_down(cand_start) - start`, which equals
`start - align_down(cand_start)` iff `cand_start = start`). With `off > 0` it is too large
by exactly `2*off`, and it also **subtracts** in the wrong direction: a run's source moves
backwards in the heap, not forwards.

**Concrete failing sequence.** A private title buffer of two runs, `start` 64 KiB aligned:
run 1 `[0, 27 MiB)` not GPU-RO, run 2 `[27 MiB, 54 MiB)` GPU-RO (the design's own shape,
just with the RO run second, or the first run later protected RW). The fallback picks the
27 MiB RO run at `off = 27 MiB`, `bias = 0`, opens the heap on `[cand_start, cand_end)`.
A dirty run at buffer offset `a = off + 4096` (4 KiB into the heap) is laid out direct.
`record()` (host/send.rs:520-526) issues a copy from heap offset `0 + 27 MiB + (27 MiB +
4096) = 54 MiB + 4096`, past the 27 MiB placed resource: a D3D12 out-of-bounds source
(debug layer error, possible device removal), or, if `2*off` still lands inside a larger
span, the bytes of a different title page (wrong geometry, the stale-mesh class). Every
direct run in that buffer is wrong by the same amount. Nothing fails closed: the gate
approves the run, and the copy succeeds from a valid but wrong address.

**Why the Card buffer may hide it.** The design lists the RO run at `0xb10000`, which
looks like the buffer's first commit, so the largest candidate may sit at `off = 0`
(GUESS from the design's addresses; not measured). If so, `bias + off + a = a` and the
first game run can look correct while the rule is broken. That is exactly why T3 as
written cannot catch it (see P2-1).

**Smallest fix.** Do not fold `off` into the returned bias. Keep `card_l0_dma()`
returning the placement bias and have `send.rs` subtract the span offset after the gate:
`source = bias + a - off` (u64, safe because the gate guarantees `a >= off` so the value
is `>= bias >= 0`). Never store `bias - off` in u64: it underflows when `off > bias`
(for example `off = 27 MiB`, `bias = 0`). Whole-buffer keeps `off = 0`, byte-identical.
Rewrite the step-4 parenthetical to `(start + a) - align_down(cand_start) = bias - off + a`
and state in words that the heap's byte 0 is `off - bias` bytes into the buffer.

## P0-2 (CODE): `l0_dma_let_go` waits on `landed_ticket()`, which subtracts `bury_lag`;
the wait cannot finish while the mapping thread is the only submitter, and every let-go
costs at least `bury_lag` submissions with the xmem mapping lock held

**What the code does.** `l0_dma_let_go` (shadow.rs:1198, wait at 1231-1237) computes
`target = submissions().0 + queue::queued()` and waits while
`host::landed_ticket() < target`. `landed_ticket()` is `FINISHED - bury_lag()`
(host.rs:773-775). So the condition is `FINISHED >= started + queued + bury_lag`, i.e.
`bury_lag` **further submissions must complete after the call**. `bury_lag` defaults to
16 on a PC whose physical memory is at most 32 GiB and 64 otherwise (host.rs:938-944,
residency.rs:621-624); this PC is 32 GB, so 16. `back()` calls `let_go` at
xmem/lowprivate.rs:272 **while holding `PHYSICAL`**, the xmem module's global mapping
mutex (`static PHYSICAL: LazyLock<Mutex<Physical>>`, xmem.rs:933), before the RO guard
(283), the copy-out (289) and `VirtualFree` (299).

**Concrete failing sequence, common case.** The title's map/unmap call runs on the thread
that also submits the title's command lists. It calls `back`, which calls `let_go`, which
waits for 16 more completions than the call. While it waits, that thread cannot submit
anything new. `queued` drains to 0 and `FINISHED` stops at `started`; `finished - 16 <
started` never becomes false. The loop burns the full 5 s, times out, calls
`host::retire` on the heap, and returns. `back()` then calls `VirtualFree`, which fails
with error 87 because the retired heap is still alive, so `back()` restores the run and
returns false: the title's mapping call fails, the run stays private, and the title got a
failure from an operation it needs. Every remap of that run does this. Even when a second
thread keeps submitting, the mapping thread stalls ~16 frames (about 1 s at the handoff's
16.5 fps) with `PHYSICAL` held, blocking every title XMem allocation, map and free on all
title threads. That is a new freeze of the exact class the project is fighting, and it
fires precisely on the Card buffer this design targets.

**Smallest fix.** In a synchronous title-blocking wait, do not use `landed_ticket()`
(its lag exists for deferred object frees, where 16 lost frames are free). Wait for the
submissions counted at the call, plus in-layout work: `FINISHED >= started + queued`
(`submissions().1`) **and** an "in-layout" counter at 0 (see P1-2). That is one or two
frames, and it is structurally correct when the calling thread is the only submitter.
Keep `retire` as the timeout fallback, and say in the text that a timed-out let-go fails
the title's mapping call (it does, by design, and the design never says so).

Must-fail: a test of the wait target with a stub (or a factored pure `let_go_target`)
that fails if it subtracts `bury_lag`; and in the A/B, no "the card did not finish"
error line at a Card buffer remap.

---

## P1-1 (CODE): `prepare_for_l0_dma` can remove `back()`'s read-only guard from a run that
is being let go; a title write can land in a page about to be freed

**What the code does.** `prepare_for_l0_dma` (watch.rs:781, walk at 791) calls
`VirtualProtect(PAGE_READWRITE)` on every committed private `PAGE_READONLY` page in the
range (815). NICK-FIXES-1 says this is "a defensive no-op here", because the private runs
are made read-write and "nothing promotes them to read-only while they stand". That is
false in one window: `back()` promotes the run to `PAGE_READONLY` (xmem/lowprivate.rs:283)
**before** copying the pages out (284-290) and **before** `VirtualFree` (299), and the run
still stands until the free. The RO guard is what makes a title write fault, so the fault
handler (`came_back`, watch.rs:6534) waits for the change of mapping instead of writing
into memory that is about to disappear.

**Concrete failing sequence.** Thread M (title map/unmap) is in `back` for run R: it has
taken the remapping guard (275), removed R from `RUNS` (277), set R read-only (283) and is
copying pages out (289). Thread G (GPU side) is creating a host copy of a title buffer
whose range contains R (a rebuild, or the buffer's first use after a remap): it reads
`runs_in` before 277, or between 272 and 277, gets R as a candidate, and calls
`prepare_for_l0_dma(cand)` after 283. `prepare_rw` sees R private and read-only and sets it
read-write (815). That keeps the write watch (CODE: only `GetWriteWatch`/`ResetWriteWatch`
reset its bits) but removes the RO guard. Thread T (title worker) writes the page. It does
not fault, so `came_back` never waits. M's copy-out may already have read the page, and
M's `VirtualFree` then succeeds because G's `place_part` has not run yet. The title's store
is lost and the section keeps the pre-write bytes; G's `place_part` then refuses (the
placeholder is gone), so nothing else compensates. If instead G's `place_part` wins the
race, `VirtualFree` fails and `back` restores the run (no loss, but the mapping call
fails, as in P0-2).

**Why it belongs to this design.** The same code exists today, but today `place_part`
cannot open on the Card buffer, so this window is never entered on the buffer the title
remaps. The per-run fallback makes it reachable. The design's PB-9 "the run going back
between the pick and place_part fails closed in private_whole" covers only `place_part`,
not `prepare`'s side effect.

**Smallest fix.** In `prepare_rw`, skip committed private pages that lie inside a noted
low private run (`RUNS` read, `lowprivate::run_covering(at)`), i.e. do not touch the
substrate's runs at all. procotos-art's stale-RO case is about non-substrate memory, so this keeps
his fix and removes the hazard. A `RUNS` read is a leaf lock and adds no order (see
attack 6). Alternative, weaker: refuse the whole fallback when `runs_in` returns a run
that is also in `RANGES` and mid-back, but there is no "mid-back" state to query today, and
dropping `prepare` on runs is simpler.

Must-fail: a test where a run is forced read-only (as `back` does), `prepare_for_l0_dma`
is called over it, and the page must still be read-only; the existing
`prepare_for_l0_dma_restores_a_stale_read_only_private_page` must be re-scoped to a
non-run page so the two cannot both pass.

## P1-2 (CODE): a submission laid out direct can have its `l0_runs` silently skipped if the
slot is taken between `prepare` and `record`

**What the code does.** `send::prepare` decides direct per run (`card_l0_dma_allows`,
send.rs:407/423) and stores `l0_runs`; `Own::record` later calls `card_l0_dma()`
(send.rs:520) and, if the slot is `None`, skips the whole `l0_runs` loop. The `Copy` still
has `l0_runs` non-empty, so `copied_any` (528) is true and no error is raised. The bytes
are never sent and the dirty bookkeeping already considers them sent.

**Concrete failing sequence.** `prepare` checks `gone` (false), records a direct run.
`let_go` (a second thread, taking the slot after its wait) takes `slot`, dropping the heap
and placed buffer. `record` calls `card_l0_dma()`, sees `None`, skips the copy. The card's
side keeps last frame's bytes for that title CPU write until the title writes that range
again. With `bury_lag` 16 the slot is taken at least ~1 s after `gone`, so the window needs
a layout that stalls more than that; but `VICTORY_BURY_LAG=0` is permitted (host.rs:942),
`host::retire` has no lag (host.rs:815-825), and a stalled submit thread (the project has
seen 600-839 ms mapping waits) can widen it. It is the same class as the stretch bug: a
title store that never reaches the card.

**Smallest fix.** The in-layout counter from P0-2: increment around `prepare` through the
end of `record` (across `send::take`/`prepare` and the `record` in `host.rs` around
9302/9682/9713), have `let_go` wait for it to be 0 before taking the slot, and assert in
`record` that `l0_runs` being non-empty implies the slot was present (a debug assertion
plus a counter). As a last resort, if the slot is gone at `record`, the copy must fall
back to the CPU side for that run (re-queue those dirty ranges), never skip.

Must-fail: a test that takes the slot between `prepare` and `record` and requires either
the bytes to be sent through the pair path or a counted refusal, never a silent skip.

## P1-3 (KIT/CODE): the central assumption is only half tested. Nothing proves the write
watch still names pages after the heap is opened

**What is tested.** T1's positive control proves `OpenExistingHeapFromAddress1` opens on
one `MEM_WRITE_WATCH` private allocation, on WARP. That is one half.

**What is not.** The design's whole safety rests on "GPU-RO means shaders cannot write it
(KIT) and the write watch finds the CPU stores (PB-12's premise)". The kit says
`PAGE_GRAPHICS_READONLY` is "[REDACTED: kit quote]" (KIT, [kit-ref:0c95a724] line 128),
which supports the shader half. It says nothing about a heap opened over a write-watched
range. CODE: the asking path calls `GetWriteWatch` over the run (`by_allocation`,
watch/lowprivate.rs:142, asking run by run). If opening a D3D heap on the range makes
`GetWriteWatch` refuse, the asking returns `None` and the path fails closed into whole
copies (safe but the design's gain is lost, and cost rises). If it succeeds but names no
pages, the title's CPU stores are silently missed and the card keeps stale bytes, which is
the exact failure the design fears. Neither direction is tested, and the game A/B only
reports `L0_OPENED` and `L0_DMA_STATS`, not "the watch saw the stores".

**Concrete failing sequence (the dangerous one).** Heap opens on a write-watched run. The
title writes a page of it. `GetWriteWatch` returns 0 pages (silently, if the host stops
tracking heap-opened memory). The refresh sees no dirty page, sends nothing, the card's
side stays stale. No error, no count catches it; the user sees stale geometry.

**Smallest fix.** Add a must-fail/positive-control pair on WARP and in the card test:
after the open, a CPU write to the run is named by the asking with reset; a GPU
(`CopyBufferRegion`) write to the run names nothing (the existing card finding). If the
first fails on the real driver, the design must state that the fallback refuses the direct
path for that buffer (fail closed), and the A/B must log the watch result for the opened
run.

---

## P2 findings

- **P2-1 (CODE): T3 as specified cannot fail on a wrong `off`.** "the title run" filled
  with "a pattern" and copied with the design's own `bias + off + a` passes if the fixture
  puts the candidate at `off = 0` or uses a uniform pattern. Fix: the fixture must place
  the chosen run at `off > 0`, fill each 64 KiB page with a value derived from its title
  address, and compare every byte; then P0-1 fails the test as written.
- **P2-2 (KIT/CODE): PB-14 says the placeholder-coalesce no-op "clears GPU-RO", the code
  keeps the record** (xmem.rs:2678-2682, NICK-FIXES-1 says so). The per-run RO spans
  depend on the keep. Say so in the design; otherwise a later "fix to match PB-14" silently
  empties the RO spans and the gate refuses everything (safe, no gain).
- **P2-3 (CODE): no re-open after `let_go`.** `gone` is never cleared and the slot is never
  refilled, so after the first remap of the Card buffer's run the buffer has no direct path
  for the rest of the process. Also, a second shadow for the same buffer (a stale rebuild)
  can open a second heap on the same run while the old slot still stands; a remap in that
  window fails as in P0-2. Say it; the A/B's `L0_DMA_STATS` will go to zero after the first
  level change and that is not a regression to chase.
- **P2-4 (CODE): "RAM held: 27 MiB instead of 174 MiB = LESS locked memory" is wrong.**
  Today nothing is held on the Card buffer (the open is refused), so this design adds 27
  MiB of locked pages, not removes 174. Also "at most one extra `place_part` per large
  buffer" is per buffer creation of every multi-run candidate, not once per process.
- **P2-5 (KIT/GUESS): the gate trusts the declared GPU-RO class against every writer,
  including DirectStorage.** PB-10/PB-19 handle declared landings, but nothing states that
  a DirectStorage or transfer write cannot target a GPU-RO run. The kit's "read-only on
  the GPU" is the contract. Name it as relied on (KIT) rather than left implicit; if the
  title ever does it, the console would fault and we would not.

---

## The seven attacks, answered

1. **bias+off arithmetic.** BROKEN, P0-1. Any candidate at `off > 0` reads `2*off` bytes
   past the intended source (out of bounds or a different page). The same expression also
   has the wrong sign. No overflow (`< 4 GiB`), no page-alignment error in the placement
   itself (`place_part` aligns to 64 KiB, `cand_start` is an allocation base, so `bias = 0`
   in the per-run case).
2. **Containment gate.** HOLDS. `l0_run_allowed` with `from >= off && to <= off + span_len`
   (design step 5) refuses a run before, after, or straddling the span. A straddling run
   cannot go direct partially: `send::prepare` (send.rs:419-428) classifies whole dirty
   runs, never splits one, so a straddling run goes wholly to the copy path. Use the exact
   `span_len`, not the aligned heap length (the design does); T2 should add a run in the
   last partial page between `cand_end` and `align_up(cand_end)` and require refusal.
3. **let_go.** The buffer range is a superset of the heap span (CODE, shadow.rs:1217
   compares the buffer's `[start, start+len)` with the changing run), so a different run
   going back drops the heap too (conservative) and the heap's own run cannot be missed.
   `back()` calls `let_go` before the RO guard and the free (xmem/lowprivate.rs:272 vs 283,
   299), so error 87 is avoided. No ABBA: `let_go` holds `PHYSICAL` and `BUFFERS` read
   only briefly, and no landing can take `PHYSICAL` (victory-hle depends on victory-gpu,
   not the reverse; Cargo.toml). BUT the wait itself is miscomputed and blocks the mapping
   thread: P0-2. And the record-after-take window: P1-2.
4. **Race between `runs_in`/`place_part`.** The narrow case holds: a run gone before
   `place_part` makes `private_whole` refuse (state is a placeholder or read-only) and the
   fallback returns `None`. BROKEN in the larger sense: `prepare_for_l0_dma` runs before
   `private_whole` and rewrites a mid-back run's protection (P1-1), so there is a window
   where memory going back to views is made writable and a title store can be lost.
5. **GPU-RO staleness.** The record follows the title's `XMemVirtualAlloc` protection
   (memclass.rs:134-167; there is no separate protection API in the kit's xmem list), so a
   re-commit updates it, and `range_is_gpu_readonly` is re-evaluated per run per
   submission. Could not construct a stale-GPU_RO-to-direct sequence through the title's
   own calls. What I could not rule out: an alias of the same physical pages at another
   VA with GPU write access; the substrate refuses aliased pages at `make` and turns a
   run back to views when a page becomes aliased (`clear`, lowprivate.rs:230-257), and
   `let_go` then drops the heap. So it holds, resting on the substrate's alias rule.
6. **Lock order.** No new order. `prepare_for_l0_dma` takes no lock (watch.rs:781-820),
   `place_part` takes none of VIEWS/GUARDS/MAPPING (inplace.rs:120-131: VirtualQuery, open,
   CreatePlacedResource), `runs_in` takes `RUNS` read only (a leaf; `make`/`back` take it
   write while holding `PHYSICAL`, no reverse). The proven order
   Views < Mapping < Guards < Pages < Opening (holders.rs:40) is untouched: the fallback
   never takes VIEWS or GUARDS. The only cross-lock wait is `let_go`'s `PHYSICAL` plus the
   atomics, and no landing can take `PHYSICAL`.
7. **WT-A1.** The fallback adds no new fault path of its own, but P1-1 can *remove* the
   guard that produces the fault `came_back` relies on (by making the page writable), and
   P0-2 can make a title map call fail. Neither is a new fault site; the first changes
   read-back behaviour (a lost store) and the second changes a return value. Both need to
   be named; if either ships unfixed, PB-21's sign-off rule is engaged, not "SILENT".

## What I tried and could not break

- Containment (attack 2) in every shape I could construct; the whole-run classification
  means no partial direct send.
- The conservative let-go superset (attack 3), including a different run of the same
  buffer and a buffer starting mid-run.
- The RO class itself: KIT says CPU read-write, GPU read-only for `PAGE_GRAPHICS_READONLY`
  (kit `[kit-ref:2ab7229e]` line 65, `[kit-ref:0c95a724]` line 128), so the
  shader-cannot-write premise is a guarantee, not an assumption.
- One home per page through the substrate: `make` refuses a page shown elsewhere
  (lowprivate.rs:373-382), and `clear` turns a run back to views when a page becomes
  aliased (244-251), with `let_go` before the free.
- No new lock cycle (attack 6).
- The whole-buffer path (`off = 0`) is unchanged and correct: `bias + a` is right there.

## What I did not check

- That the 27 MiB GPU-RO run is one allocation in the game's real memory, and its actual
  `off` in the Card buffer. Both are MEASURED/THEIRS claims from NICK-FIXES-1 and the
  design; I did not re-measure. If the largest candidate is at `off = 0`, P0-1 is masked
  on the first run.
- That the real driver (RTX 5080, 616.56) opens a heap on `MEM_WRITE_WATCH` memory, and
  whether `GetWriteWatch` still works on it (T1 and P1-3 are WARP only).
- Whether the title ever writes a memory range it declared GPU read-only (shader, copy
  engine, DirectStorage). The design trusts the kit class; I did not survey the title.
- `docs/anchors/LOCK_ORDER.md` in full (I used the generated primitive list and
  `holders.rs`), and `land.rs` beyond PB-19's statement.
- The `VICTORY_BURY_LAG` values in the actual launcher env (I used the code default for a
  32 GiB PC, 16; a launcher override would change P0-2's cost, not its shape).
- Cost in milliseconds: out of lens A; the `bury_lag` wait is a stall, not a per-frame cost.

## Must-fail tests this design still needs (beyond T1-T5)

- T6: after the heap opens on a write-watched run, a CPU store is named by the asking
  (with reset) and a `CopyBufferRegion` write is not. MUST FAIL if the watch goes silent.
- T7: the let-go wait target does not include `bury_lag`; a let-go with no concurrent
  submitter returns without the 5 s timeout and without `back`'s free failing.
- T8: `prepare_for_l0_dma` leaves a run that is in `RUNS` read-only; the run's page must
  still fault (or stay RO) after the call.
- T9: `record` never skips `l0_runs` silently; a slot taken between `prepare` and `record`
  sends the bytes another way or counts a refusal.