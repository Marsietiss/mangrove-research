# RING-POOL-HOST-REFUTE-B: cost, evidence, can-it-fail-safely

Independent refute, lens B (cost / evidence / can-fail-safely). Documents only: no build, no
run, no exe, no subagents. Target: `W\RING-POOL-HOST-DESIGN-1.md` (design sub-agent, 2026-12-02).
Code checked against `build-ringbook` head `20ab44597` (xmem.rs, xmem/lowprivate.rs,
inplace.rs, placeonion.rs, shadow.rs, watch/lowprivate.rs, watch.rs). Contracts: repo
`docs/contracts/zero-copy.md` (PB-1..24) and W `docs/contracts/` (WT-A14, WT-A19, CP-A25,
GX-A23). Runs: `rel045-dev2-check/substrate/bvh-runs/20261202-180920/181819/182125`.
Contributor package `ref/wt-memory-source-20261202` = IDEAS-ONLY, never copied.

Sources first: graphify-code (XMemMapPhysicalPages, lowprivate make/back/clear),
graphify-notes (S3-ASK-LOOP-1, asking cost), graphify-kit through the contract files that
cite the kit pages (the kit graph itself was not re-walked; every rule used here is already
kit-cited in `docs/contracts/`). Exa not connected (reported, not worked around; the question
is our substrate plus local measurements).

Every claim is labelled CODE / MEASURED / THEIR S / GUESS. Limitations: I_Lim = implementation
or host-API choice; U_Lim = unknown; H_Lim = proven hardware. No em dashes. No kit text, no
game titles, no console company names.

## Verdict

**BUILD-WITH-CHANGES. Scope: BUILD STAGE 1 (COUNT) ONLY. STAGE 2 (host-open, mode S) as
costed: DO NOT BUILD (I_Lim: cost/risk, not an impossibility).**

The design's own stage-1 count is worth building and is not what this refute blocks. What it
blocks is the stage-2 justification as written:

- P0-1: the 2-5 ms is a double count against the arm the design quotes. That arm already runs
  the private write-watch substrate (`VICTORY_LOW_PRIVATE_WATCH=1`), L0 DMA on the ring, and
  per-reservation asking coalescing. Guards, ring copy and asking coalescing are already there.
  The one-allocation delta is the per-run asking split, unmeasured and plausibly ~0.
- P0-2: give-back cannot restore the old placeholder path as described. The design commits a
  fresh region (no placeholder); per-piece `MEM_PRESERVE_PLACEHOLDER` has no placeholder to
  preserve, and the only in-tree precedent makes the freeing allocation with
  `MEM_REPLACE_PLACEHOLDER` at a placeholder base.
- P0-3: give-back waits for the heap's flights (up to 5 s) and on timeout the release fails
  (error 87) and the title's mapping call returns null. The heap covers the whole region, so
  per-piece give-back does not avoid a whole-region let-go. This is a stall class, not a
  2-3 ms copy-out.

Stage 2 may become buildable after stage 1 and a corrected estimate, with the fixes below.

## P0 findings

### P0-1 (evidence / cost): the quoted baseline already contains the mechanisms the estimate claims

MEASURED. The 42.39 ms matched OFF baseline comes from the substrate rig whose `my-settings`
is all-on. Every substrate run in that window carries the same switches:

- `20261202-181819/env.txt`: `VICTORY_LOW_PRIVATE_WATCH=1`, `VICTORY_LOW_L0_DMA=1`,
  `VICTORY_ASK_FLUSH=1`, `VICTORY_ASK_ONCE=1`, `VICTORY_UNIFIED_BACK=0`.
- `20261202-182125/env.txt`: the same, plus `VICTORY_PLACE_RING_LEN=ae00000`.
- `20261202-181819/victory.log` (one frame): "87.1 askings made run by run (237.4 runs asked,
  0.0 refused), 4.72 ms in them, 5744 MB walked ... 26.5 whole-reservation walks"; L0 line:
  "since the start a heap opened on 1 card copies (28311552 bytes)".

So in the arm the design quotes (42.39 ms):

| Design component | State in the quoted arm | Delta from one allocation |
|---|---|---|
| guards gone inside the pool | already gone: mapping calls are private write-watched runs (`xmem/lowprivate.rs:1-36`, `make` 380-473) | 0 |
| asking one walk per flush | already coalesced per reservation per flush (`watch/lowprivate.rs:197-241`; `coalesce_by_res`), 26.5 walks/frame measured | only the per-run split (237 runs asked to ~27); same bytes, same flushes |
| ring copy ~0 | already L0: one heap on the 27 MiB run | 0 |
| compare/land 0-1 ms | NOT in this arm: `UNIFIED_BACK=0`, so GPU-RO landings remain (see P1-3) | depends on a different switch, not the pool |

The measured asking at 4.72 ms / 5744 MB / 26.5 walks matches S3-ASK-LOOP-1 (`S3-ASK-LOOP-1.md:1-16`:
"asking 4.5 ms / ~4927 MB walked / 95 askings per frame; the coalescing (ASK_FLUSH=1) cut the
count (504 to 95) but per-copy askings still walk individually"). Coz caps the causal weight of
the whole ask region at about 0.7 ms (`WORKBOARD.md` 11:2x and 11:4x lines; "region 10.5 ms,
frame on ~50.1 vs off ~50.85, causal ~0.7 ms ONLY"). A one-allocation region does not stop the
per-copy walks that S3 identifies; only S3's `ask_reservation_once` does, and S3 is a separate
design.

Named measurement that decides it: the stage-2 A/B must declare its OFF arm. With
`VICTORY_PLACE_POOL` unset and `LOW_PRIVATE_WATCH=1` kept, read `askings made run by run`,
`runs asked`, `whole-reservation walks`, `ms in them`, `MB walked`, plus guard faults, copy MB,
and land/compare ms attributable to pool pieces. If the arm is the shipped path instead, it must
be `LOW_PRIVATE_WATCH=0`, and then the comparison measures the lowprivate substrate's value
(already parked at 3.7 ms/frame asking, `PROJECT.md` "Judged, do not re-run"), not a new
pool-specific win.

Smallest fix: state the arm in section 5 and 6; re-derive the estimate per component against
that one arm; drop every component already present in it; the honest remaining delta is the
per-run ask split (P1-1) and any GPU-RO piece not yet L0'd (stage 1).

### P0-2 (can it fail safely): give-back cannot restore a placeholder it never made

CODE. Design 2.1 step 1 creates the region as
`VirtualAlloc2(..., MEM_RESERVE | MEM_COMMIT | MEM_WRITE_WATCH, PAGE_READWRITE, ...)` at a
system-chosen address (`RING-POOL-HOST-DESIGN-1.md:289-293`). There is no placeholder allocation.
Design 2.4 step 3 then says "VirtualFree(piece, MEM_RELEASE | MEM_PRESERVE_PLACEHOLDER) restores
a placeholder part. Map the piece's pages as views" (`:371-375`).

The only in-tree precedent works for a different shape. `xmem::lowprivate::make` calls
`VirtualAlloc2(base, len, MEM_RESERVE | MEM_COMMIT | MEM_REPLACE_PLACEHOLDER | MEM_WRITE_WATCH,
...)` at a placeholder's base (`crates/victory-hle/src/modules/xmem/lowprivate.rs:417-427`), and
`back` frees that allocation with `MEM_RELEASE | MEM_PRESERVE_PLACEHOLDER`
(`lowprivate.rs:304`). The replacement is what preserves the placeholder. A fresh allocation
with no placeholder underneath has nothing to preserve. If the free fails, `back` keeps the run
and returns false (`lowprivate.rs:309-336`), and `XMemMapPhysicalPages` returns null
(`xmem.rs:1621-1622` for `clear`; `:1650-1652` for `make`). The title's mapping call fails.
Every refusal does NOT leave the old path byte-identical for this case.

The design's deferred open makes it reachable in game: if the device is not up, the region is
committed and pieces are split and mapped, and the heap opens "at first use or on the submitting
thread's tick" (`:300-302`). A `HostRefused` there must give back at addresses the title already
holds.

Named failing test (host, in `inplace`/`xmem` test groups): create a region exactly as 2.1 does,
force an alias give-back, then assert (a) the title's VA is still a placeholder part, (b) a
`MapViewOfFile3(..., MEM_REPLACE_PLACEHOLDER)` into it succeeds, (c) the bytes are the copied-out
bytes. As described, step (a) fails because there is no placeholder.

Smallest fix: reserve the placeholder at the title's address first, then replace the whole of it
with the one committed region (`MEM_REPLACE_PLACEHOLDER`), so the address range is
placeholder-backed. Then host-test that a sub-range free with `MEM_PRESERVE_PLACEHOLDER` works
at 174 MiB. If it does not, give back the whole region (one free) and re-reserve a placeholder
at the exact base with a defined failure handler. The exact Windows semantics are not in the
offline mirror (`ref/api-docs/win32-docs/desktop-src/Memory/free-virtual-memory.md` absent;
no `MEM_PRESERVE_PLACEHOLDER` hit under `ref/api-docs`). That is U_Lim until a host test.

### P0-3 (can it fail safely): give-back stalls up to 5 s and then fails the title's mapping call

CODE + MEASURED. `l0_dma_let_go` waits for the card: `L0_IN_LAYOUT` to 0, then
`started + queued` submissions to finish, bounded at 5 s
(`crates/victory-gpu/src/shadow.rs:1718-1740`, `:1771`, `:1793-1802`). On timeout the heaps are
retired rather than dropped (`:1813-1822`, error line "the card did not finish before a private
run went back to views; ... the title's mapping call fails and is retried"). The heap then still
stands, so the caller's `VirtualProtect`/`VirtualFree` fails 87 and the title's mapping call
returns null, exactly the `lowprivate::back` path the design reuses
(`lowprivate.rs:262-304`; `xmem.rs:1621-1622`).

The design's heap is one placement buffer over the whole region (`:295-298`), and L0 reuses it
(`:394-402`). `l0_dma_let_go` marks every shadow whose heap overlaps the changing range
(`shadow.rs:1745-1766`). A give-back of any piece therefore lets go the whole-region heap and
waits for every flight that named it. The design's "bounded per piece ... largest 27 MiB ~2-3 ms
copy-out" (`:186-192`, `:642-646`) counts the copy-out only, not this wait. The prior refutes
already named this class: ZEROCOPY-L0-PERRUN-1-REFUTE-A P0-2 and S6-COW-REFUTE-B P0-3
(`WORKBOARD.md` 05:47 and 10:3x lines). The current code fixed the target but kept the 5 s bound
and the failed-release outcome.

Named measurement: in the stage-2 run, count give-backs per frame and their wall time (a new
counter around the give-back), and the `L0_DMA` let-go and timeout counters. Stage 2 must show
zero give-backs in game, or a bound far below the freeze class (mapping waits of 600-839 ms are
already a known freeze signature, `MAX-MORNING.md` 19:2x).

Smallest fix: gate stage 2 on stage-1 counting alias/unmap/remap = 0, and state that a nonzero
rate stops the design until a heap-free give-back exists (no L0 on the pool pieces, so the free
does not wait on the card), or per-piece heaps with their own let-go.

## P1 findings

### P1-1 (evidence): the asking arithmetic is per walk, not per frame

CODE + MEASURED. Design 2.5: "coalesce_by_res unions the asked pieces into ONE GetWriteWatch walk
per flush ... ~800 us for 174 MiB, once per flush instead of ~21 full walks/frame"
(`:389-393`). The measured runs show 26.5 whole-reservation walks per frame and 4.72 ms in them
(`20261202-181819/victory.log`). The walk is per flush; a frame has ~26.5 flushes. One walk of
174 MiB at the in-code 477 us/100 MB is ~830 us, so one walk per flush is 26.5 x 830 us = ~22 ms
if that rate held; the measured rate is ~1 us/MB, so 26.5 x ~174 us = ~4.6 ms, which is the
measured 4.72 ms. Either way, the design's number is a single walk and it omits the per-frame
multiplier. S3-ASK-LOOP-1 computes the same mechanism honestly: "~17 flushes x 185 MiB = ~3.1 GB
= ~2.8 ms vs 4.5 ms" (`S3-ASK-LOOP-1.md` Cost). Coz caps the causal prize at ~0.7 ms.

The one-allocation change does not reduce the walked bytes or the flush count. It changes the
run split inside each coalesced walk (237 runs asked per frame to about 26). That saves the fixed
cost of about 200 kernel `GetWriteWatch` calls per frame, which is unmeasured and not the
design's stated mechanism.

Named measurement: the asking line's `runs asked`, `whole-reservation walks`, `ms in them`, `MB
walked` before and after, plus Coz ask on/off (both exist). The A/B must show a resolved change
in `runs asked` with `MB walked` flat, and the frame must move by no more than the Coz causal
bound.

Smallest fix: replace 2.5's sentence with "one walk per noted reservation per flush, 26.5
flushes/frame measured; the one-allocation delta is the run split only (about 200 fewer kernel
calls/frame, unmeasured)", and quote S3's 2.8 ms and Coz's 0.7 ms as the bounds.

### P1-2 (evidence): the guard component is the lowprivate win, already present in the quoted arm

MEASURED (theirs) + CODE. The design's 1-3 ms cites "84-85% of ALL guard write faults in this
region" (`:592-597`). The contributor's own numbers: 341,854 guard events in 22,338 frames, about
15 a frame, "against about 247 before the ring left the guards"
(`memory-at-the-source.md:1060-1068`). So the ring's guards are about 232 faults/frame; at the
measured 7-9 us/page and 16-20 us all-in (S6-COW-REFUTE-B) that is 1.6-4.6 ms, which matches the
design's 1-3 ms. But in the quoted arm the ring already left the guards (private write-watched
run, `LOW_PRIVATE_WATCH=1`), so this component is already banked there. It applies only against
the shipped `LOW_PRIVATE_WATCH=0` path, where it is the value of the already-parked lowprivate
substrate, not of one allocation.

Our own guard take measured 0.25 ms in the copy job (`WORKBOARD.md` 12:50 CRIT2 line: "ask 2.19
ms, ... guard take 0.25"), which is a narrower metric than the contributor's fault count but
shows our accounting differs.

Named measurement: stage 1 counts pool guard faults in the arm that will be compared, with a
forced guard fault inside the pool as the positive control (see P1-6).

### P1-3 (evidence): compare/land assumes unified_back=1 while the quoted arm is UNIFIED_BACK=0

CODE + MEASURED. Design 2.5: "GPU-RO pieces leave (unified_back=1 default, no land)"
(`:404-407`). The runs the design quotes have `VICTORY_UNIFIED_BACK=0` (env files above). With
`UNIFIED_BACK=0` the GPU-RO ring is declared and landed; the ring count run measured 7.5 MB
fetch/frame, 0.63 ms wait and 1.2 ms land CPU, with the 0.02-0.06 MB/frame put-back
(`WORKBOARD.md` 08:5x and 18:2x lines; `RING-PUTBACK-1.md`). Mode S keeps the card copies, so
this cost stays unless `VICTORY_GPU_RO_LEAVES` (`max/substrate-wire 32b6f0f8f`) or
`unified_back=1` is also in the arm. The estimate's 0-1 ms is therefore measured against a
different config, not the one it compares.

Named measurement: the run's land/fetch/compare counters and `L0_RING` put-back under the
stage-2 arm, with and without `GPU_RO_LEAVES`.

### P1-4 (evidence): stage 2 is not gated on the stage-1 alias/unmap rate

The design's stage 2 is unconditional ("Stage 2: host-open one block, mode S", `:549-570`); only
stage 3 says "Do NOT build whole-pool give-back as the hot path if it fires every frame"
(`:571-584`). Stage 2 already contains the give-back and its P0-2/P0-3 failure modes. Stage 2
must be gated on stage 1: alias = 0, unmap/remap = 0 in game (or a stated rate with a bounded
give-back), plus the host test of the placeholder restore. Otherwise the first level unload (or
a per-frame remap) meets the 5 s wait class.

Named measurement: stage 1's mapping-call census (`pages, same/new/alias/unmap/remap`) and the
give-back counter.

### P1-5 (can fail safely): the watch probe is one-shot and blind to later silence

CODE. `write_watch_probe` asks with flags 0 (no reset) into room for 64 pages
(`inplace.rs:764-799`). Opening a write-watched allocation names all its pages (MEASURED on the
card: 1,277 MiB in 20 parts, all 326,912 pages; `inplace.rs:775-780`). At 174 MiB (44,544
pages) the probe therefore returns `Many` (ERROR_INSUFFICIENT_BUFFER) whenever the open named
anything, and `l0_watch_silent` treats `Many` as healthy (`shadow.rs:1507-1519`). It catches a
fully silent open (`Pages(0)` or `Refused`) but not:
- a watch that stops answering after the first reset;
- a partial silence (some sub-range untracked);
- the slow-but-answering case, which is the measured one (4.7 ms/frame, P1-1).

The design's U_Lim "the probe decides" (`:302-306`, `:652-654`) overstates the probe. Named
test: write one pool page from the host every N frames and assert the next asking names it; if
not, give back. M23 (alias counter) does not cover this.

### P1-6 (tests): stage-1 counters need in-game positive controls

M23 covers only the alias counter. The stage-1 decision rests on counts of guard faults, mapping
calls, asking ms/MB, and copy/compare ms attributable to pool pieces. A zero without a positive
control proves nothing (CONDUCTOR). Add, inside the count build and behind the count switch:
a forced guard fault in a pool page, a forced alias, a forced pool copy, and a forced host write
into the asking's canary page, each asserted to move its counter during the run (not only in a
unit test).

### P1-7 (cost): one-time costs are omitted

CODE + MEASURED. The open locks every page into PC memory: 70 ms and 256 MB working set for an
untouched 256 MiB (`inplace.rs:15-17`); the prior refute measured 14-17 ms per 64 MiB
(`WORKBOARD.md` 05:47, ZEROCOPY-L0-PERRUN-1-REFUTE-A P2). For 174 MiB: about 38-48 ms, close to
the design's ~50 ms GUESS, so that number is fine. Missing:
- the one-time copy-in of up to 174 MiB from the section pages into the region, which replaces a
  near-zero view map today;
- the one-time first-refresh send of the whole pool, because the open names all pages dirty
  (`inplace.rs:775-780`);
- the heap open at first use on the submitting thread (`:300-302`), a possible 40-50 ms hitch.
Named measurement: load-time delta and the first-refresh copy MB.

### P1-8 (can fail safely): the deferred-open failure has no safe fallback

Design 2.1 step 2: "If the device is not up yet: book Waiting, open at first use" (`:300-302`).
By first use the title holds the address, has split pieces, and may have mapped pages. A
`HostRefused` then needs the same placeholder restoration as P0-2, at addresses the title
already holds. The reservation-time HostRefused is safe (base is null; the old placeholder can
be made at any address). The deferred one is not, as written.

Smallest fix: defer the open only until the first map call, and if it fails before any piece is
split, free and remake the placeholder; after a split, keep the region (no heap, CPU copies, no
L0) or give back with the P0-2 mechanism. State which.

## P2 findings

- P2-1 resident memory: +174 MB (the private region duplicates the section pages; the design
  keeps both, `:80-84`, `:104-109`) against a free-RAM floor observed at 0.6-1.5 GB
  (`WORKBOARD.md` 08:5x reap line; `MAX-MORNING.md` TOOL HAZARD). Affordable, but it is 10-30%
  of the observed headroom, not a rounding error. Print free RAM in the run line.
- P2-2 initial window: the committed region is readable and writable zeros where the placeholder
  is PAGE_NOACCESS (`xmem.rs:158-166`). A title read of a hole no longer faults, and a write
  into a hole is kept or overwritten by a later copy-in. Today a hole access faults, so this is
  presumably unreachable; count title accesses to holes (the design's SILENT item 5 counts reads
  only, `:274-277`).
- P2-3 `XMemVirtualQuery` state change: a committed region reports `MEM_COMMIT` and host
  `PAGE_READWRITE`; a placeholder reports `MEM_RESERVE` and `PAGE_NOACCESS`, and the hook maps
  that to `flags = 0` (`xmem.rs:342-360`). A title query of the pool would change from 0 to
  GRAPHICS. Count title queries of the pool in stage 1.
- P2-4 WT-A14 SILENT list: the design counts the RO copy-out window (`:266-271`) but not the
  timeout outcome (title mapping call fails and is retried, `shadow.rs:1735-1740`). Add it; if
  reachable in game it needs sign-off, as it changes what the title sees.
- P2-5 labelling: PB-6 ("a heap span must lie in ONE allocation") and the error-87 rule ("a heap
  open on pages forbids decommit/release/protect") are host-API/implementation limits, so I_Lim,
  not H_Lim (`:631-638`). PB-13 (GPU DMA does not set CPU dirty bits) is the H_Lim. The design's
  own hard rule forbids presenting an I_Lim as hardware.
- P2-6 "L0 reuses the placement heap" is a new shadow path: `try_open_low_l0_dma_on` currently
  opens its own heap with `inplace::place_part` (`shadow.rs:1386-1498`). Add a must-fail that the
  reused heap is the placement's and that no second heap/flight authority exists.
- P2-7 mode P (Q7 below): the design's treatment is correct; no change asked.

## Answers to the seven questions

1. **Payoff.** Not grounded as written and optimistic against its own quoted arm (P0-1, P1-1,
   P1-2, P1-3). Mode S removes, versus the shipped `LOW_PRIVATE_WATCH=0` path: guards inside the
   pool (232 faults/frame, 1.6-4.6 ms at the measured 7-20 us), and enables L0 on the pool. It
   adds the write-watch asking, measured at 4.1-5.1 ms/frame wall and about 0.7 ms causal. Versus
   the quoted arm (`LOW_PRIVATE_WATCH=1`, L0, ASK_FLUSH=1) it removes essentially nothing: the
   one-allocation delta is the per-run ask split, unmeasured. Our measured share of the 24 ms
   preparing is not yet measured at pool granularity; stage 1 must count guard faults in the
   compared arm (with a forced fault), the asking runs/walks/ms/MB per pool piece, the per-call
   count, copy and compare/land ms per pool piece, and the alias/unmap rate. Is it honest?
   The 24 ms baseline and the 10.9 ms copies are real; the 2-5 ms attribution is not.
2. **Watch at scale.** The probe is a real control only for open-time total silence. At 174 MiB
   it returns `Many` by construction (all pages named at open, 64-page buffer), and it runs
   once. A watch that answers but slowly is the measured case (4.7 ms/frame, 26.5 walks); a
   later silence or a partial silence is invisible. Add a per-frame canary page (P1-5). The
   design's fail-closed on the probe is sound for the one failure it can see; it is not a
   running guarantee.
3. **Cost added.** About 38-50 ms open (MEASURED per-MiB cost), +174 MB resident (the region
   duplicates the section pages), a one-time 174 MiB copy-in and a one-time 174 MiB first send
   (P1-7). On ~2 GB free it is affordable; at the observed 0.6-1.5 GB floor it is 10-30% of the
   headroom. One-time at load is likely hidden; an open on the submitting thread's tick is a
   possible 50 ms hitch.
4. **Can it fail safely.** Three paths do not leave the old path:
   (a) give-back from a fresh commit has no placeholder to restore (P0-2);
   (b) give-back waits up to 5 s and on timeout the release fails 87 and the title's mapping
   call returns null (P0-3);
   (c) the deferred-open failure at first use hits the same hole (P1-8).
   Default off is plausibly byte-identical (M22); the failures above are all on the switched-on
   path.
5. **Give-back hot path.** If aliases/unmaps fire per frame, whole-region give-back is a stall,
   not a win: the heap is one over the whole pool, so every give-back is a whole-region let-go
   with a flight wait, and the per-piece copy-out bound does not apply (P0-3). Stage 1 does
   measure the rate, but stage 2 is not gated on it (P1-4). The gating is unsound as written.
6. **Must-fail M1-M23, P1/P2.** M1-M11, M13-M16, M18-M22 are real controls (each fails without
   the fix or with a wrong implementation). M12 is real only if the give-back can restore the
   old path (P0-2). M17 is not clearly satisfiable: chunking the copy-out does not shorten the
   RO window unless the free/re-map is also chunked, which one per-piece free cannot do
   (P0-2/P0-3). M23 is adequate for the alias counter only; the other stage-1 counters have no
   positive control (P1-6). Missing controls: a running watch canary (P1-5), a forced guard
   fault inside the pool, a forced first-refresh send, give-back wall time, the title query
   state (P2-3), and hole accesses (P2-2). P1/P2 (card and asking canaries) are real.
7. **Mode P gating.** Correct. The design does not build value 2, refuses and counts it until
   the PB-18 gate is met (PACE_COUNT + the GX-A23 hold + user sign-off + a road picture check,
   `:413-430`, `:571-584`). The contributor's 10 ms is treated as unverified live mode P at the
   beach with the picture unchecked, and their mirror was about even (27.1 vs 28.7 ms at
   unequal draws, `:426-429`). The PB-18 "IMPOSSIBILITY" sentence is correctly re-labelled
   I_Lim/U_Lim. One addition: our own live-read cost of a pool the card reads many times
   (THEIRS 91-100 ms class) and the read census should be in the same gate.

## What I tried and could not break

- The one-allocation premise: PB-6 is real and the fresh commit satisfies it by construction.
- The switch-off byte-identity plan (M22) is structurally sound if every hook is behind one
  `wanted()` read, as the design says.
- The mode S flight-snapshot argument: keeping the card copy as the snapshot is the right answer
  to PB-18, and the upload-snapshot control passed.
- The silent-watch fail-closed trigger: `Pages(0)`/`Refused` is a correct fail signal, just not a
  running guarantee.
- The address cap below 2^37 and the host-pool choice over card memory (the crawl is a real
  H_Lim for CPU-read pools).
- The alias refusal (PB-2) as the contract-safe answer to sharing.
- The read-only copy-out guard and the came_back re-make (WT-A14) as a per-piece mechanism, once
  the placeholder and heap questions are answered.

## Not checked

No build, run, exe, or game. Exa not connected. The kit graph was not re-walked (the contract
files cite the kit pages; the rules used are the design's own citations). The exact Windows
`MEM_PRESERVE_PLACEHOLDER` semantics are not in the offline mirror (U_Lim, needs a host test).
The title's alias/unmap rate, the pool's guard share in our build, and the per-frame flush count
are unmeasured; stage 1 decides them. The 27 vs 174 MiB probe difference is not a page-locking
question only: the design's region also adds a second 174 MB of pages (P2-1).

## Handback

Note: `W\RING-POOL-HOST-REFUTE-B.md` (this file).
Verdict: BUILD-WITH-CHANGES, stage 1 count only; stage 2 as costed DO NOT BUILD (I_Lim).
P0: P0-1 double count against the quoted arm; P0-2 give-back cannot restore a placeholder;
P0-3 give-back waits up to 5 s and then fails the title's mapping call.
P1: P1-1 asking per walk vs per frame; P1-2 guard component already banked in the arm; P1-3
compare/land assumes `unified_back=1` while the arm is `UNIFIED_BACK=0`; P1-4 stage 2 not gated
on the alias rate; P1-5 one-shot probe; P1-6 counters without in-game positive controls; P1-7
one-time costs omitted; P1-8 deferred-open failure path.
One board line, prefixed `MAX-RINGPOOL-REFUTE-B`, appended ASCII.