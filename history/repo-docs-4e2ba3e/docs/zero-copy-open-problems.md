# Zero-copy open problems (conjecture / unchecked)

These are the live conjectures. None is declared impossible; each is labelled by limitation
class: H_Lim = proven hardware limit, I_Lim = implementation limit, U_Lim = not yet understood.
A conjecture stays open until a count, a canary, or a proof closes it.

## OP-1 (U_Lim): the snapshot path / consumption ordering (PB-18, revised)
A queued GPU copy (CopyBufferRegion) reads LIVE title memory at execution, so it is NOT
inherently a flight-private snapshot. The revised contract asks for the relevant completion
signals and the actual consumption ordering. Open: characterize exactly when a direct copy
is correct (source frozen between record and consumption), and prove or bound it. The
epoch-frozen snapshot and a consumption-order bound are candidate cures; neither is verified
on the road picture yet. A Lean formalization of the model is in progress.

Sharpened 2026-12-03 by an independent refute of a proposed cure. PB-18 is a PER-CHUNK rule,
and the hazard is a chunk given back and taken again INSIDE ONE FRAME, before the queued
draw that reads it has executed. Frame-level pacing therefore does NOT prevent it: holding
the next frame's origin bounds frames, not chunks, so the title can still recycle the chunk
within the current frame. A design whose must-fail models only INTER-frame reuse passes with
such pacing ON while the hazard remains, i.e. the test passes if the claim is false. The
required mechanism is a per-chunk give-back hold plus write prevention, and its must-fail
must exercise the intra-frame sequence. RelevantDone (which completion signal the title
actually keys reuse on) is still unidentified and is a prior dependency: identifying it as
the frame origin does not close the intra-frame case. Frame pacing is SILENT in the
contracts, so any default change there needs sign-off; that silence is implementation
freedom, not freedom to violate an observable synchronization guarantee.

UPDATE (2026-12-03): the hazard is now OBSERVED in world, not hypothetical. A per-page hold
count (run 20261203-095234, exe 762dbbb5c, threshold 0.20 fixed before launch) returned
verdict=ANSWERED, probe=pass, blind share 0.015 (armed for 98.5% of held part-time), S1
byte_hit 29106 / false_share 53040, and the ring book recorded EPOCH_VIOLATIONS=1. The title
DOES write bytes on held pages and reuse a chunk inside the frame, so a per-chunk hold plus
write prevention is required. The new observer is armed in world; the earlier menu figure
(0.996 blind) is a scene artefact and must not be quoted as the road result. OPEN: S2's upper
bound would_fire=0 contradicts S1's non-zero lower bound on the same run; S2 may be
no-observation on the views substrate and must not be read as an upper bound until a positive
control settles whether its zero is no-events or no-observer. The signal-gating cure ("hold
every told signal until its generation retires") is measured to prevent NONE of the observed
hits (run 20261203-124658: 81% of byte hits have no signal of ours pending, 0 released early;
holding would cost 128418 waits / 5566.8 ms summed), so it is retired (G-13). Route (b)
"immutable while held" is closed by measurement for the pool; route (c) with write prevention
remains (U_Lim).

## OP-2 (U_Lim): causal frame value of the settle wait (OPEN opportunity, not banked / not disproven)
The ~8-9 ms settle wait is measured and card-bound (C5 card 7.8-8.85 ms). Its CAUSAL frame-ms
is unproven. A Coz causal pass on the settle region is INCONCLUSIVE: Coz virtual-speed pauses
CPU threads and cannot shorten a card-bound wait, so a null on/off delta is not evidence of
headroom. The decisive test is an INTERVENE A/B: build the correctness-preserving compare-first
cure (skip the wait only when bytes are provably equal through consumption) and A/B on/off at
matched draws, measuring BOTH eliminated waiting time and frame time. If wait drops ~8 ms but
frame time is unchanged, that is evidence of headroom; if frame time drops, the wait was causal.
Compare-first would remove ~0.95 of title-wrote refusals (CMP zero-change 0.95/1.00). Until the
intervene A/B, do not credit the wait as fps and do not dismiss it as headroom.

UPDATE (2026-12-03): Coz is now ported onto the count line (VICTORY_COZ, 84c2eda0b + 684102ee1,
Coz-conformant: per-thread debt, all frame-work threads and the presenting thread delayed,
waits forgiven, null region, dose sizes, slowdown mode). A causal pass on the settle region is
now POSSIBLE, but the caveat stands: Coz cannot shorten a card-bound wait (gpu_wait is a
control, never a ranking), so a null delta is still not evidence of headroom. The decisive test
remains the INTERVENE A/B. No Coz session has run yet; no ms is credited.

## Classification principle (applies to every open problem)
A measurement technique's inability to demonstrate a speedup is NOT evidence the speedup is
impossible. Label the limit: H_Lim = proven hardware; I_Lim = implementation; U_Lim =
understanding or method. A null result from a method that cannot exercise the region (e.g. Coz
on a card-bound wait) is U_Lim/I_Lim, never H_Lim. Keep the opportunity open until an intervene
test closes it.

## OP-3 (U_Lim): the refuse-less payoff on the settle wait
How many title-wrote refusals had ZERO changed bytes (the compare-first candidates)? The
byte-compare control compared 0 in the first count run; enabling it is pending. This decides
the "refuse less when bytes are equal" cure (~0.65 waits/frame).

## OP-4 (I_Lim): descriptor pack/prune prize on the translation pool
Out-of-table buffer views + emit-only-read descriptors: the prize is the translation-pool /
lane wait, not the submit thread. Count translation ms per kind and per thread, the lane wait
on recordings, and the present wait first. Prune must keep descriptor-array slots (a shader
may index past named entries); pack must refuse typed/strided views (format+stride matter).

## OP-5 (I_Lim): the pool census gate + the pool alias rate
Fix the reservation-shape gate so the real upload-pool placeholder is booked and its 5 pieces
attach; then read the true alias/unmap/remap rate and the one-allocation residual. The pool
host-open stage 2 stays parked (see graveyard) regardless; the alias rate is for the record.

## OP-6 (I_Lim): give-back cannot restore a placeholder
A committed RESERVE|COMMIT region cannot be freed back into placeholder pieces
(MEM_PRESERVE_PLACEHOLDER needs a placeholder). Any pool host-open give-back must release the
whole region and re-reserve it as a placeholder at the same base, then split and map views.
Unbuilt; cost/risk parked.

CORRECTION (2026-12-02): the give-back problem is AVOIDED, not solved, on a reference line.
If the five placeholder pieces are never created (one committed allocation answers the
reservation, and the guest's split / protect / map operations on it are no-ops), there is no
placeholder to restore and no give-back to perform. The constraint stated above is still true
for a region that WAS committed as pieces; it is not a wall against the substitution route.
See G-5 and OP-9.

## OP-7 (U_Lim): GPU-bound shader descriptor-resolve inflation
On the GPU-bound 1440p RT configuration the frame is shader-instruction inflation
(descriptor resolve ~25.7% of translated instructions, SALU/SGPR pressure). A different
subsystem/config from the CPU-bound shop bar; the descriptor-resolve dedup / one-record lever
is unmeasured here.

## OP-8 (U_Lim): title-blocked time is not fully observed
The settle census sees only room/present/drain hooks; fences and frame origin are not seen,
so title-blocked ms is UNKNOWN. Closing this needs the missing hooks.

## OP-10 (I_Lim): road artifact test kit exists; the capture and the attribution are what remain
CORRECTION (2026-12-02): the earlier entry here said there is NO road save and NO recorded
coordinates, so the artifact cannot be reproduced on demand. That claim is WITHDRAWN. The
coordinates and the save exist and are recorded; see `docs/road-artifact-test-kit.md`.

What exists (evidenced in the kit doc):
- Road spot x = -2292, y = -5547, z = 3, heading 0, clock 12:00, on foot, gameplay camera,
  256 lists. Primary record: run 20261202-094222 `env.txt` `VICTORY_START_SPOT=-2292,-5547,3,0`
  and `victory.log` lines 1670 / 14424 / 14942; `ledger/runs.jsonl` records the same spot for
  16 runs on 2026-12-02.
- Save: title 7952987A, `data-9376` on the substrate rig. The stable road-era snapshot
  `data-9376-backup-ringhost` (2026-12-02 18:09) loads in the road scene about 66 m from the
  spot (run 180920 `victory.log` line 5208). Progress save sha256 and size are in the kit doc.
  The save binary is not committed (personal game progress, live/moving, 204 MB data dir).
- Recipe: artifact config (`LOW_L0_DMA=1`, `UNIFIED_BACK=0`, `CARD_STEPS=2`, `L0_EPOCH_CLASS`
  off) plus the teleport; clean control adds `L0_EPOCH_CLASS=1` (runs 094222 / 095849 clean).

What is still missing (the open part):
- A recorder capture showing the artifact at the spot. It was seen by eye in run 070512
  (user-driven, no recording); the recorder refused starts during the road runs (disk below
  25 GB; a stale window-pinned capture was active). No dedicated road footage exists.
- A recorded teleport run with the artifact config at the spot (the 16 recorded road runs all
  used the clean `L0_EPOCH_CLASS=1` config).
- The in-game mechanism attribution: put-back lost-write (RING-PUTBACK-1, confirmed by code)
  vs premature-completion / flight-snapshot (PB-23, card canary FAIL) are distinct and neither
  is attributed in-game.

Class: I_Lim. The test artifacts exist; the remaining gaps are a capture and an attribution
run, not a hardware limit, and not a missing save or coordinates. Until the capture and the
attribution run land, the road artifact stays OPEN and UNATTRIBUTED: no release note or
finding may cite it as fixed, as reproduced on camera, or as caused by a particular mechanism.
The shop-front bar still cannot substitute for the road scene.

UPDATE (2026-12-03): the intra-frame reuse hazard is now observed in world at the shop (A1, run
20261203-095234: 29106 byte hits on held pages, 1 epoch violation), which the road attribution
run can build on. The road artifact itself stays OPEN and UNATTRIBUTED: no capture at the road
spot and no in-game attribution of put-back lost-write vs premature-completion yet. The shop
observation does not substitute for the road scene.

## OP-9 (I_Lim): re-implement the direct-read ring route behind a switch
The large prize is the ring block in PC memory read by the card DIRECTLY, not a card-side copy
of dirty runs. Reported 35 -> ~25 ms on a reference line, and it removes the asking cost
entirely (~4.5 ms/frame that a copy route still pays). Route: one committed allocation answers
the ~185 MB ring reservation (site 1e8649f), whole and below 2^37, opened as one card heap; the
guest's split / VirtualProtect / map-physical operations on that block become no-ops. Nothing
copied, nothing asked, nothing guarded. Demonstrated on the reference line, NOT in our build;
our ring gate is still blocked by the five-piece substrate (G-5, OP-6).
Constraints measured on that line, all of which a re-implementation must keep:
- PC memory, not card memory: our own CPU reads descriptors out of the ring, and in card
  memory those reads made frames take 800 ms or more.
- Cached pages cost the card ~1.7x more per draw than write-combined ones, but the net is
  still ~10 ms better.
- The allocation must be below 2^37, or shaders that read memory by address read zeros.
- Writer coverage: the second allocator (a two-ended ring per buffer kind, cursors at
  +0x77ae340) and the transform-job writer are separate sources a partial hook set misses.
  CORRECTION (2026-12-02): the figures "~99.9% of guard faults" and "~60% of the remaining
  faults" were reported to us and are NOT in the reference package; they are withdrawn as
  package measurements. The package's own numbers: the ring is 84-85% of ALL guard faults;
  with the ring out of guards, 247 -> 8 faults/frame on the launcher scene and ~15 on the
  mover scene; the instruction book MISSES 4.8-6.6% at best.
- The direct-read host pool needs NO instruction book and NO guards: the card reads live guest
  PC memory and there is no landing copy, so the put-back hazard does not arise on that route.
  The elaborate writer book belongs to the separate mirror line, which is parked. Do not
  conflate the two.
Correctness: for the DIRECT-read route the live read is how the console works, and the guest's
own fenced reuse of ring chunks is the mechanism that keeps it correct ("the pool has a chunk
back once the card is done with it"). That is a reported mechanism, NOT proven by a must-fail
test, and the reference's own picture check for this route is not recorded. It is U_Lim under
our completion timing, not H_Lim, and it is a concrete candidate answer for RelevantDone. For
the COPY route the consumption-ordering obligation still stands (OP-1).

UPDATE (2026-12-03): route (b) "the held bytes are immutable" is closed BY MEASUREMENT for the
pool. The cause-hold count (run 20261203-124658) split 42692 write-while-held byte hits: 0
released early, 81% (34775) title writes with NO signal of ours pending, 19% after the card was
seen done. The title rewrites held pool bytes on its own bookkeeping, so a live read with
"nothing copied, nothing asked, nothing guarded" is NOT admissible today: only route (c) with
write prevention remains (U_Lim). The contributor's own note marks the host pool PB-18
unproven. The error-87 range lock and the committed-section requirement are measured on our
card (see zero-copy-measured-2026-12-03.md); the allocation-shape blocker is I_Lim, removable.

## OP-11 (I_Lim): the 64 KiB-mark-only unchanged reads -> 4 KiB tracking / writer hooks
About 29.4 MB/frame of unchanged refresh sits under 64 KiB-only marks (a PROXY upper bound on
what finer tracking could remove; run 20261203-110231). By source (run 20261203-123403, ~32.8
MB): guard REST 15.79, guard another-view/mapping-change 11.77, guard title-write fault 2.96,
kernel all-16 2.06. The kernel all-16 lump is genuinely whole at 4 KiB (not a granularity loss).
The guard protects whole 64 KiB blocks while the OS protects per 4 KiB (I_Lim); a mask of the
faulted 4 KiB alone would lose later stores into the opened block.
The alias link (CODE inference, U_Lim until the split runs) says the another-view and REST
buckets are mostly the CPU view's title writes propagated to the GPU view, so writer hooks
telling exact 4 KiB parts on EVERY view could reach ~30.5 MB, not just REST+fault (~18.8).
What closes it: run the built stage-0 split (alias write vs mapping change, alias rest vs own
rest) and the writers' census (3f11b43db + fd2a8142a); if few writers cover most, build stage-1
hooks (the guard stays armed as backup, a check value byte-compares for changes neither told nor
faulted); rank the guard/asking/refresh regions with Coz first; confirm ms with a matched-draws
timing A/B. The frame-ms prize depends on whether the submitting thread waits on these helper
reads inside its fanout (the named copies split run is pending). Hooks do NOT address mapping
changes. Class I_Lim (guard block size, hook coverage); the alias share U_Lim until run.

## OP-12 (I_Lim/U_Lim): the texture-generation skip, pending an in-game check with a positive control
The prize is measured: 21.0 MB/frame of hash-turn re-reads with an unwritten signal, 0.00
changed over 88 frames, 1.22 ms summed (runs 20261203-122744 / 123403). The four review P1 (hot
window skipped, lost bump between samples, overlapped file read, off->on toggle) are fixed on
max/texgen2 (head 3a6a75e23) with a check_plant positive control and an integer missed-writers
line. What closes it: (1) a check_plant run whose line says CAUGHT (else VOID); (2) a check run
over the boot video, the loading animation, a streaming section AND the heavy spot reading
"missed writers: 0 among N" with "hash changed with generation moved: M>0" (M=0 and K=0 = NOT
EXERCISED); (3) then 1 vs 0 at matched draws plus the user's eye on the boot video. Writers
through a view we are never told of remain unseen (U_Lim); the bump is keyed by address, not
physical page (open P2). No ms credit until the timing A/B. Class I_Lim for the mechanism,
U_Lim for the unseen-writer coverage.

## OP-13 (I_Lim): the ms value of the ownership trim is not measured at matched draws
The ownership trim (no fetch/land of the GPU-read-only ring pieces) has only count-run upper
bounds (~0.3-0.6 ms fetch wait + up to 1.2 ms land CPU + unmeasured GPU hash/compare), never an
on/off A/B at matched draws. It is parked behind the put-back / late-upload correctness fix
(the trim's first step), and the A1 observation (29106 byte hits on held pages, 1 epoch
violation) strengthens the need for that fix. What closes it: the correctness fix, then a
matched-draws timing A/B with the picture gate (both arms correctly rendered). Do not credit
the upper bounds as fps. Class I_Lim.

## OP-14 (U_Lim): the launch-to-launch spread is unmeasured
Today's four windows give a within-run resolution (pooled 60 s block sd 0.83 ms, SE of a 4-min
run mean 0.41 ms; 1 run/arm resolves +/-1.28 ms at 95%, 3 runs +/-0.74 ms), but no two of
today's runs share exe and arm, so the BETWEEN-launch spread is not included. Until an A/A
session (OFF vs OFF2, same exe and folder, 3+3 launches) measures it and its run-mean sd is
passed to the comparison, every verdict is at most PROVISIONAL. What closes it: run the staged
A/A recipe. Class U_Lim (a method limit, not a hardware one).