# Zero-copy findings (checked / measured)

State legend follows the swarm-map model: CHECKED = measured or code-verified here;
CONJECTURE = unproven, see zero-copy-open-problems.md; DEAD = see zero-copy-graveyard.md.
All numbers are from our rig (RTX 5080, Series S profile, 720p->1080) at the shop-front
measurement spot, matched draws, unless labelled as a donor/other-config figure.

## CHECKED: memory placement is a banked PERFORMANCE win
- In-place unified memory (host write-watched private substrate + per-run L0 DMA heaps on
  GPU-read-only runs) removes the CPU upload copy for the GPU-RO ring: ~0 MB copied up per
  frame, card reads via CopyBufferRegion of dirty runs.
- A donor/other-config figure (1206x680, RT off) reports 38.7 vs 24.55 fps for in-place
  unified memory; on our shop bar the placement+asking stack measures ~1-2 ms over the
  no-placement baseline (~42.4 ms/frame). Performance only; semantic correctness is a
  separate, pending audit (see open problems).
- Asking coalesced per reservation per flush (one write-watch walk) is banked; the
  read census (our own CPU reads by kind) gates placement homes fail-closed.

## CHECKED: the settle wait is real and card-bound
- One relay_wait per frame on the submitting thread, ~8-9.3 ms, split:
  title-wrote-the-writer's-bytes ~4.8-6.4 ms (0.65-0.73 waits/frame) and
  plan-made-again ~2.9-3.3 ms (0.27-0.30 waits/frame).
- It is dominated by CARD execution wait (7.8-8.85 ms); landing-to-pending-empty is only
  0.2-0.4 ms. So reordering landings does not remove it.
- The byte-compare control (title bytes at check vs after the wait) compared 0 in the count
  run, so the "refuse less when bytes are equal" payoff is NOT yet measured (open problem).

## CHECKED: which submit/descriptor levers are already banked
- Run-based page mapping + in-place retention, table reuse (table_same), root views and the
  table memo, and the Series S render-target reserve (1536 MB) are already present/on.
- The heap-ticket round-coverage lever is LIVE in the measured arm (relay on by default +
  the async submit lane), not inert; its measured ceiling is ~0.11-0.63 ms (under a 1 ms bar).
- The only un-banked potentially-large submit lever is descriptor pack/prune (out-of-table
  buffer views + emit-only-read descriptors); its prize is the translation-pool / lane wait,
  unmeasured here (count first).

## CHECKED: the pool census gate mis-recognizes the pool
- With the pool census on, 0 reservations were booked (414 rejected, 5 orphan piece-splits):
  the reservation-shape gate does not match the real upload-pool placeholder, so alias /
  unmap / residual counters read 0 and are meaningless until the gate is fixed.

## CHECKED: the first machine-checked refinement of production code (L5)
- `l0_span_allowed` is verified IN PLACE against an unbounded-integer architectural spec
  (Verus / Z3), with no verification-only twin. See `l5-status.md` for the scope and the four
  independently reviewed conditions. Three lines of executable code plus its constant.
- The executable body is token-identical under the ordinary build and under verification, and
  its compiled machine code is instruction-identical to the original body. Ghost annotations
  are erased: absent from the rlib and the exe, no runtime cost.
- Scoped to that one function at that one commit. Not the caller, not placement eligibility,
  not the subsystem, not the crate. Lean remains the architectural specification.

## CHECKED: the smallest live unit is the registered buffer, not the ring
- The serve lookup asks for a placement covering the WHOLE registered buffer, and the
  placement predicate requires `start + len <= placement.end()`. A ring-only placement
  therefore cannot serve the registered buffer, and the buffer falls back to the copy path.
- Verified independently by two refuters. Consequence: per-piece graduation INSIDE a
  substituted buffer does not work as written, and the GPU-writable pieces cannot be deferred
  while the GPU-read-only pieces are served live. Sub-range serve would be a real code change
  with its own correctness burden, not a configuration.

## CHECKED: an intermediate state already banks the asking prize without removing guards
- The ring book already implements BOOK-LIVE: guards stay armed, the book replaces asking, and
  a miss falls back to asking. This captures the asking win with the guard as backstop, at a
  lower coverage bar, and needs no permanent canary.
- Guard removal is the further, riskier step. With guards off, an independent byte-canary
  becomes the only unbooked-writer detector and must run permanently, which can cost more than
  the asking it replaces. Graduation should therefore target BOOK-LIVE by default.

## CHECKED: the guard-fault log is blind to writes while a page is open
- A shadow comparison against guard faults alone can produce a false zero: a write that lands
  while the page is open never faults. Any coverage claim needs an independent byte-canary as
  the authority, not the guard log.
- Related: the book's epoch-violation counter rises only on take/give-back, so an in-place
  rewrite of a still-held chunk reads zero. The live-read route has no destination for the
  existing copy-route canary to compare, so it needs its own witness (a GPU-side readback arm
  plus a write-before-fence counter, with an injected early-done positive control).

## CHECKED: the placed serve really does remove copy, fetch and land
- For a genuinely placed range the card handle is none, the copy/fetch/land paths return early,
  and the landing and merge-relay counters return zero. Both refuters attacked this and could
  not break it. The put-back hazard is removed by construction for that range, not guarded.
- This does NOT extend to a hybrid where a refused piece is filled by the card inside the host
  region: that has no view and no write watch, and keeps the lost-write hazard.

## CORRECTED: the tell-versus-ask cost comparison
- An earlier "tell 5.95-6.92 ms vs ask 3.5 ms = LOSS" headline used a SINGLE-ASK mirror figure.
  The PER-SUBMIT ask is 6.6-7.4 ms, which is the fair baseline for a per-flush route, making
  tell roughly BREAK-EVEN. The tell was measured guards-on in check mode.
- The 93.4-95.2% coverage figure is guard-fault-based, an upper bound blind to open-page
  writes. The negative conclusion about the instruction book is sound on COVERAGE (residual
  writers never told), not on a proven cost loss.

## CHECKED (2026-12-03): refresh volume per frame and its outcome split
- MEASURED, still in-world view. The camera did not follow the teleport, so these windows
  measured the load-in view, not the shop front; the same view in every run, so the internal
  comparisons hold (see Method notes). Two runs of the refresh-by-outcome count (off by
  default, proportions only):
  - run 20261203-101209 (exe 762dbbb5c, 95 frames, mean 5656 draws, band 3131-7022 WIDE, so
    the scene-drift caveat applies): refresh ~70 MB/frame; first 1.31, changed 11.56, echo
    0.74, unchanged 56.74 MB (~81% read and found equal).
  - run 20261203-110231 (exe 08b35f3eb, 94 frames paired, draws 3458-3826 TIGHT, 4-minute
    window): refresh 62.57 MB/frame; first 0.26, changed 8.31, echo 0.86, unchanged 53.13
    (~85%). About 15-19% of the refresh is needed for the copy to be current.
- CODE: kernel-watched memory already tracks at 4 KiB (the kernel answer is per 4 KiB page,
  folded into a 64 KiB page plus a 16-bit part mask). Unchanged bytes under a real 4 KiB mark
  are same-value writes, not a granularity loss; finer tracking can only help where the mark
  is 64 KiB alone (guarded view memory, a whole note, or a seeded part).
- CODE+MEASURED: the launcher already sets the own-writes part switch on, so our own writes
  were marked by 4 KiB in these runs and do NOT explain the 64 KiB-only marks (the planned
  own-writes A/B is moot).

## CHECKED (2026-12-03): the unchanged refresh, by reason and by source
- MEASURED (run 110231, unchanged 53.13 MB/frame, the reasons sum exactly): 64 KiB-mark-only
  "nothing in the 64 KiB changed" proxy 21.86; texture "its signal said unwritten" (hash turn,
  hot, exact) 21.21; 64 KiB-mark-only "a sibling 4 KiB changed" proxy 7.55; range edge 1.39;
  4 KiB mark same value 0.72; plain copy 0.28; texture written 0.13; whole-range fallback NOT
  REACHED; unattributed 0.
- The two lumps need two different fixes: 64 KiB-only marks (29.4 MB) and texture re-reads
  despite an unwritten signal (21.2 MB). Same-value writes under real 4 KiB marks are
  negligible (0.72). 4 KiB write tracking would still read 33.16 of 62.57 MB: it saves at most
  29.4 MB, a PROXY upper bound (those pages have no 4 KiB signal, so true 4 KiB tracking would
  still read any same-value write there).
- MEASURED by source (run 20261203-123403, census+class, ~32.8 MB/frame under 64 KiB-only
  marks): guard "reported before, no opening since" (REST) 15.79; guard "another view / a
  mapping change" 11.77; guard title-write fault 2.96; kernel write watch all-16 2.06.
- MEASURED cause x outcome (123403, 88 frames): guard-no-write 30.19 MB of which CHANGED 2.72
  (so the guard bucket is NOT droppable, it hides real writes); texture unwritten-signal 20.78
  MB of which CHANGED 0.00; guard title write 6.35 (3.40 changed); kernel watch 3.90 (1.15
  changed). Allocator reuse 0.00 MB; alias remaps ~4.4 MB/frame.
- I_Lim: the guard protects and opens whole 64 KiB blocks while the OS protects per 4 KiB. The
  fault gives the exact address, but after the open the whole block is writable and later
  stores into it are unseen, so a mask of the faulted 4 KiB alone would lose writes. 4 KiB
  guards would make each written 4 KiB fault once (up to 16 faults where 1 now); cost unmeasured.
- CODE inference (U_Lim until the split runs): the "another view" and REST buckets are mostly
  the CPU view's title writes propagated to the GPU view (a write through one view opens or
  rests the other). Writer hooks telling exact 4 KiB parts on EVERY view could therefore reach
  ~30.5 MB of the 32.8, not just REST+fault (~18.8). The stage-0 split (alias write vs mapping
  change, alias rest vs own rest) and a writers' census are built (3f11b43db + fd2a8142a, count
  only); the run is pending. Hooks do NOT address mapping changes.

## CHECKED (2026-12-03): the census instrument's own cost (why census-arm ms are never credited)
- MEASURED, same still view, 4-minute windows, in-world draws >= 3000:
  - OFF control (run 20261203-124021, exe ce2d6f27a, 48 frames at 3781 draws): 25.89 ms/frame
    (sd 2.08), preparing 18.57, copies 8.91 ms / 47.7 MB. The default path is not regressed.
  - census-only on ce2 (122744): 39.33 ms / preparing 33.31; census+class (123403): 41.32 /
    35.47; census-only on 08b (111121): 31.51 / 23.38.
  - So the census costs ~5.6 ms on 08b and ~13.4 ms on ce2 (the source/reader/cause bookkeeping
    kept with the census alone). The A1 hold count (095234) ran at 12.7 fps / 78.5 ms/frame
    versus ~31 fps / 32 ms for the same spot without it.
- Therefore NO absolute ms from a census or count arm is credited; those arms give proportions
  only, and timing comes from census-OFF runs at matched draws. The earlier "31.5 ms baseline"
  was a census arm; the real baseline here is 25.9.
- CODE: the source/reader/cause bookkeeping was moved back behind the judging switch
  (3391a11b1), so the census alone makes none of it (a test asserts zero records and the same
  bytes taken); its cost should return to the 08b figure.

## CHECKED (2026-12-03): copies ms is the submitting thread's wall view, not the thread sum
- MEASURED time by cause (census, 91 frames): guard-no-write 29.7 MB / 4.43 ms; guard title
  write 5.8 MB / 1.91 ms; texture hash turn unwritten 21.0 MB / 1.22 ms; kernel watch 4.3 MB /
  0.45 ms; all causes 64.3 MB / 8.42 ms summed over threads, of which only 0.91 ms (~11%) is on
  the submitting thread. Most refresh reads run on helpers.
- CODE: the frame line's copies figure is the submitting thread's view, its own work plus the
  WALL of the fanouts it waited for (helper thread sums are taken out, the flush wall put in).
  In run 111121, 9.29 ms of the 9.57 ms copies is outside the timed refresh reads (fanout waits,
  journal askings, lookups, locks, texture hashing/detiling in the front flush).
- CODE: texture time is hidden inside copies. When textures refresh in the front flush, the
  flush subtracts their time from the textures field and adds its whole wall to copies, so
  "textures 0.0 ms 21.9 MB" means the time is inside copies, UNMEASURED separately, not zero.
  Copies also double-counts a refresh flushed inside a step copy (the named split's remainder
  shows it).
- A byte saved is worth ~0.149 ms/MB summed over threads but only ~0.016 ms/MB of submitting-
  thread time directly, unless the submitting thread waits on those reads inside its fanout. A
  named copies split (16 exclusive parts summing to the frame line's copies) is built under the
  existing live prep_split switch (3391a11b1); its run is pending and decides that wait share.

## CHECKED (2026-12-03): the guards' lock wait is small here, unlike the contributor's figure
- MEASURED guards' lock wait (all threads, median over the in-world window): 2.23 ms (OFF
  124021, 269 takes), 2.26-2.30 ms in the ce2 census arms, 5.5-6.1 ms on 08b. A contributor
  note reports 20.7 ms (alias protection under the lock) and 15.2 ms (unlocked), ~7x higher at
  the same fault rate.
- MEASURED faults/frame agree: 175-208 aliased (still view), 186 on the CPU view (road). Here
  0.0 faults are handled under the guards' lock (alias protection outside the lock is a
  launcher default); the contributor's "every fault under the lock" does not hold for this
  tree. Alias armings: ~170-190 other views armed a frame outside the lock, ~1.9-2.0 ms all
  threads.
- So "the guards' lock is the big guard cost" does not carry here. The guard cost in this tree
  is re-reads (REST 15.79 MB/frame), not lock waiting. GPU-view copy cost: contributor 15.9 MB
  / 20.5 ms summed; ours 15.21 MB / 12.28 ms thread-sum (road): MB agree, our ms ~40% lower.

## CHECKED (2026-12-03): the intra-frame reuse hazard is OBSERVED in world (A1)
- MEASURED (run 20261203-095234, exe 762dbbb5c, per-page hold count, threshold 0.20 fixed
  before launch, switches verified, in world at the shop front after teleport, 6551 draws in
  the line; a single-line reading, so the scene-drift caveat applies and it should be re-read
  as a window): verdict=ANSWERED, probe=pass, blind share 0.015 (the observer is ARMED for
  98.5% of held part-time).
- S1 lower bound would_fire NON-ZERO: byte_hit 29106, false_share 53040, while_marked_open 922,
  on armed part-time (faults looked at 1625461). The ring book (check mode, hooks 6/6) booked
  346199 spans, readers_noted 220923 (~64%), give_backs 346199, and EPOCH_VIOLATIONS=1 (recorded
  once the observer could see it).
- This establishes that the title DOES write bytes on held pages and at least one epoch
  violation occurred: the intra-frame give-back-and-take-again hazard (OP-1 / PB-18) is
  OBSERVED, not hypothetical, and a per-chunk hold is needed.
- OPEN accounting disagreement: S2 upper bound would_fire=0 on the same run contradicts S1's
  non-zero lower bound if both measure the same events; S2 may be no-observation on the views
  substrate and must NOT be read as an upper bound until settled (see OP-1).
- The menu-scale A1 (run 065703) read blind share 0.996 (cause neighbour 280699 of 281901 ms),
  a SCENE ARTEFACT, not the road result. In world the observer is armed 98.5%, the opposite of
  the menu. The count arm cost 78.5 ms/frame, so it is not a timing arm.

## CHECKED (2026-12-03): holding signals until retirement prevents none of the observed hits
- MEASURED (run 20261203-124658, exe ce2d6f27a, cause-hold count, still view, NOT a timing arm):
  verdict=ANSWERED, blind share 0.015, probe=pass, epoch_violations=0 (the earlier road run had
  1). S1 byte_hit 42692 split by what the ownership layer knew at the write: released-early (a)
  0; card-done signal-told (b) 3477; card-done not-told (b) 4440; NO SIGNAL OF OURS (c) 34775 =
  81%; generation-changed (d) 0; unknown 0. false_share 108249: a 0, b 24657, c 83592.
- Holding each told signal until its flight retired would have made the title wait 128418
  times, 5566.8 ms summed, longest 3.1 ms, and prevented NONE of the observed hits: signals are
  already told only after the card is seen done; 81% of hits are title writes on its own
  bookkeeping with no signal of ours pending (only a copy, copy-on-write or a faulting hold
  protects those under zero copy); 19% landed after the card was done (hold over-long, not a
  hazard). Gating signals costs waits for no prevented hit.
- Caveats: readers are recorded on the host queue only; "done" is landing bookkeeping that lags
  the card; counts are cumulative over the run.
- Consequence: PB-18 route (b) "the held bytes are immutable" is closed BY MEASUREMENT for the
  pool (the title rewrites held bytes on its own bookkeeping). Only route (c) with write
  prevention remains (U_Lim). See OP-9 and graveyard G-13 / G-15.

## CHECKED (2026-12-03): memory-pressure mode is a confound; the load stall was configuration
- MEASURED inventory (in world, 256 lists): private 18.7-19.9 GB, working set 10-19.4 GB (the
  OS trims hard, ~13.9k page faults/s, so the working set swings with pressure), PC free 0.45
  GB; system commit 61.7-72.6 of 97.2 GB (commit is NOT binding here, physical RAM is). Pressure
  turns ON at <= 1536 MB free and OFF at >= 2560 MB.
- All four of today's measured windows ran with pressure ON in the exe's CRITICAL memory mode
  (free 186-1468 MB). The bench derives the mode from the last transition before the window and
  REFUSES comparisons across modes; "no pressure warning in the window" would have passed
  vacuously. CODE: the biggest RAM item we own (the windows, 2.8 GB, ~85% resident) is missing
  from the pressure warning line.
- The A1 load stall (seven launches stuck at the menu) was first attributed to memory pressure,
  then isolated: the count-OFF run and the previous exe failed identically, so the code was
  exonerated. The root cause was the settings file silently skipped (LF-only line endings, see
  Method notes): no control port came up, no input was sent, and the title never left the menu.
  Memory pressure was real and contributing, not the whole cause.
- Zero copy is not bound to lower RAM by itself: it lowers RAM where it deletes the windows or
  the CPU sides of card copies; everything else it does is copy time (research, CODE).

## CHECKED (2026-12-03): the texture-generation skip prize is measured; its safety check is pending
- MEASURED: the hash turn re-reads 21.0 MB/frame of guarded textures whose write signal said
  unwritten, with 0.00 changed over 88 frames, at 1.22 ms summed over threads (runs 122744 /
  123403). A per-4KiB-page generation bumped by every known writer (our writes, file and
  streaming completions, shader writes put back, remaps and reuse) lets a live switch
  (texture_gen 0/check/1, off byte-identical) pass over the hash turn when the generation did
  not change and the texture is not exposed.
- Independent review verdict: RUN CHECK ONLY, DO NOT RUN 1. Four P1 each make a stale texture
  PERMANENT (not 8 frames late): the hot window is skipped too; a bump between the two samples
  is lost for good; an overlapped file read completes after the bump window (no bump, no fault);
  the off->on toggle loses every write made while off. Plus no in-game positive control.
- All four P1 are fixed on max/texgen2 (head 3a6a75e23) with a positive control (check_plant
  drops the bumps of one writer class; a run whose line does not say CAUGHT is VOID), an integer
  "missed writers: K among N", and "hash changed with generation moved: M" (M=0 and K=0 = NOT
  EXERCISED). The in-game check is STILL PENDING and must cover the boot video, the loading
  animation, a streaming section AND the heavy spot; a still-shop window alone says nothing
  about those writers. No ms credit until a matched-draws timing A/B (OP-12).

## CHECKED (2026-12-03): Coz causal profiling is ported onto the count line
- CODE: VICTORY_COZ (84c2eda0b + 684102ee1, off by default, one relaxed load per site) is a
  Coz-conformant virtual speedup: per-thread debt, every frame-work thread and the presenting
  thread delayed at lock-free progress points, waits forgiven (card waits NOT forgiven), a null
  region, dose sizes (0-100%), a slowdown mode, and the 16 copies parts as regions. Virtual
  frame ms = the frame line's ms minus the presenting thread's printed sleep.
- It ranks guard / asking / refresh / texture regions by causal frame-ms; it CANNOT rank waits
  (gpu_wait, fan_wait, lock_* are controls) and cannot credit ms by itself (the fix's timing A/B
  is still required). The title's own threads are not delayed, so contention with them is
  under-read. No session has run yet (OP-2).

## Method notes
- Matched draws at a fixed spot is the bar; us/draw alone drifts (an earlier "~14%/draw"
  placement claim was scene drift, draws unmatched, and is withdrawn).
- Count-only stages change nothing; every behaviour change is behind a switch, default off.
- Settings-file line endings (2026-12-03): the launcher reads the settings file ONLY with CRLF
  endings; an LF-only file is skipped WHOLE, silently. A read-modify-write that normalized
  newlines turned several runs into plain default launches (no count arm, no control port), and
  their menu stalls said nothing about the code. A file-content guard did not catch it (the
  lines were right, just never read). Rule: after any settings edit, verify CRLF by byte count
  AND verify the switches appear in the run's env before reading any counter.
- Scene drift (2026-12-03): a teleport hold expires (hold_frames=120) while the position stays
  pinned; draws swung 2369-7317 across consecutive frame lines. A single line reading is not a
  measurement. Re-pin with a long hold and read a WINDOW averaged within a draw band; compare
  arms at matched draws.
- Camera not following teleport (2026-12-03): the "shop" window runs measured the load-in view,
  not the shop front; the same view in every run, so internal comparisons hold, but the spot
  label was wrong. The bench now holds the camera explicitly and records the camera mode; a
  moving run needs per-waypoint draw repeatability, and a still-view win must be confirmed
  moving before it is claimed for play.
- Camera-hold spin (2026-12-03): the bench's camera reference was taken from the first
  get_camera after in-world, which returned an exact 0/0 (the floats not yet filled), and the
  correction loop injected the whole unclamped error with one sign learned from one heading
  sample, so a wrong sign/gain grew the error geometrically (endless spin). Fixed: a per-step
  clamp, per-axis signs, a divergence guard plus a gain-independent no-progress backstop,
  ignoring an exact 0/0 until a non-zero reading, a verified reference (two reads with growing
  observation counters), and a settle check that falls back to teleport-only re-pins. Lessons:
  a fixture reference must be verified; a control loop that can diverge needs a backstop
  independent of its learned gain; an exact 0/0 sensor reading is "not yet valid", not a heading.
- Stale release exe (2026-12-03): a run folder carried a release exe predating the refresh
  commits; the regression gate builds TEST binaries, not the release exe, so a clean gate does
  not mean the run exe carries the change. Rule: verify the run folder exe hash equals a release
  build of the intended commit, and verify the expected new line appears before reading counters.
- Launch-to-launch spread (2026-12-03): today's windows give a within-run resolution (pooled
  60 s block sd 0.83 ms, SE of a 4-min run mean 0.41 ms; 1 run/arm resolves +/-1.28 ms at 95%,
  3 runs +/-0.74 ms), but no two runs share exe and arm, so the between-launch spread is NOT
  included. An A/A session is staged; until it runs, every verdict is at most PROVISIONAL (OP-14).