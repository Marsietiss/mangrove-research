# DONE-LADDER-1: place every source-reading copy on the PB-18 event ladder (design, 2026-12-02, DOCS ONLY, NOT BUILT)

Switch `VICTORY_DONE_LADDER=1` (launch_var, default 0 = off: every hook returns at one relaxed-bool test, no allocation, byte-identical).
Worktree `build-count-launch` (max/count-launch: PACE_COUNT + GPU_RO_LEAVES). COUNT ONLY: no wait, no changed return, no title byte.
Question: does the title's existing sync (fence / origin / present) already govern ring reuse? If every copy sits on "legal / proven
safe" and none on "confirmed", snapshots / rechecks / ownership tracking may be unneeded on the DMA path (GUESS, perf prize).
Sources: PB-18 (zero-copy.md L81-191), SNAPSHOT-AUDIT-1 (RE-JUDGED), PACE-COUNT-1, PB23-TITLE-SYNC-1, RINGBOOK-1, and code read in
build-count-launch (fence.rs 55-130, 231; host.rs 6803 late_signal; shadow.rs 8272/8370/8400; send.rs 772; throttle/count.rs 377/500).
NOT used in this docs-only pass: code graph, kit graph, Exa (kit promises taken from GX-A12 / GX-A21 / CP-A2 text already in the
contracts, own words). Re-check every line number in the worktree before building.
Log filter: Play-mangrove.cmd is not under W (only build-ab-ceiling/play-coolfox/Play-mangrove-*.cmd) so its line 45 was NOT checked.
Sibling Play-0.2.0-dev.11-count1.cmd line 56 passes `victory_gpu::host=info`; log under that target at info; the builder verifies
in the launcher actually used (else add the target, one line).

## 1. Done signals (what the title can be told, where we hand it)
Every hook records `(kind, id, t_ns, flight_no, submit_seq)`: one relaxed store into a 256-slot ring per kind, drops counted.
| Kind | Site | Told when | Record |
|---|---|---|---|
| F-read | fence.rs `completed_called` (title GetCompletedValue) | at the read | fence, value returned (highest value the title SAW); store only on change |
| F-event | fence.rs `set_event_on_completion` (already reached: SetEvent now) and `signal` (231) waking waiters | event set | fence, value |
| F-block | blocking wait (`block_until`, fence_narrow / settle) returning | wait returns | fence, value |
| Origin | frame.rs `wait` after the token fetch_max (~L384), `throttle::frame_wait` | token handed (S_OK or S_FALSE+token) | token T, frame T-P |
| Flip/Present | frame.rs FLIP tick; present landed in the throttle book (`try_landed`) | tick / landing | token, present no |
| Label/Queue | `queue::signal`, `signal_x`, `signal2_x` via `host::late_signal` (L0: applied as `Late::Signal` after flights, host.rs ~10504) | applied | fence, value |
Per kind keep `told_up_to[kind]` = highest flight the title was told done through that kind (PB23-TITLE-SYNC-1 `told_flight`).
Contract: a fence value the title read is a promise (GX-A12); a frame origin is a promise about frames, not chunks (GX-A21); present
completion is a frame event. Origin/flip are clock ticks with no landing condition by default (PB23 (b)): they are told for flights
not yet landed. They are the POTENTIAL-rung source.

## 2. Card-side read completion
Free (level 1): the consuming flight's landing (`card_done`, landing code host.rs ~10585 / `landed_items`). Every copy of flight N is
read no later than land_t(N): an UPPER bound `r(X) = land_t(N)`, no GPU work added. It cannot tell "read at once" from "read at the end",
so a copy with a done signal before land_t is POTENTIAL, never confirmed on this alone.
New marker (level 2, `VICTORY_DONE_LADDER=2`): after each source-reading copy group in the same command list, one `WriteBufferImmediate`
(or timestamp `EndQuery`) of the group id into a small readback slab, mode AFTER-previous-writes. In-order completion of copy then marker
is UNPROVEN here (Exa not consulted; U_Lim): confirm D3D12 marker-after-copy semantics before level 2; if not proven stay at level 1.
Cost per marker: one 4 B write + one command, about 0.3-1 us to record (GUESS), no stall (slab read at landing on the host side).
Batch: ONE marker per submission per contiguous group of runs, not per run.

## 3. Relevant done (which signal the title keys ring reuse on) - count only, never assumed
Ring book (RINGBOOK-1: take +0x5c280, give-backs +0x1f75eb0 / +0x24749d0, `submissions()`) gives the give-back time g(C) of chunk C and
the reader flight of its spans. For each give-back and each kind K compute whether K had a signal covering the reader flight BEFORE g
(`covers`) or not (`uncovers`), over all reuse cycles n. K is "relevant (observed)" if covers == n and uncovers == 0 over a full run;
none qualifies = "relevant: none found". Alternative evidence (static, U_Lim): the ring allocator's take path reads a fence value.
A kind that fails covers == n is "not relevant" and MUST NOT feed rungs 4/5 (test e).

## 4. The ladder per copy (one verdict each; counts and MB per rung)
Times for copy X (flight N, source chunk C): r = read bound, d = first RELEVANT signal covering N, g/take = give-back / re-take of C,
w = title write to C's read bytes (write-watch journal asking number, or ringbook `reuses` with reader > finished).
1. LEGAL: r before any done signal of any kind for N, or X is a snapshot / immutable (PB-18 a, b).
2. PROVEN SAFE: relevant fence done told only after r (consuming fence retires after the read, no earlier signal).
3. POTENTIAL: some done signal for N (relevant or not) told before r; nothing else seen.
4. CONFIRMED (done before read): d < r and C given back or re-taken in (d, r).
5. CONFIRMED HAZARDOUS REUSE: rung 4 and a write w to the read bytes in (d, r). Only this rung is a console-contract violation
   (PB-18 told-done epoch, CP-A25). Rungs 1-3 never are; "safety not proven" internal rows (audit 2, 5, 7) stay internal.
One line per second, `tracing::info!(target: "victory_gpu::host")`: "done ladder (VICTORY_DONE_LADDER=1): L0 runs r1/r2/r3/r4/r5 (MB);
lane copies r1..r5; relevant K|none covers n uncovers n; told F-read n F-event n F-block n Origin n Flip n Label n; level; markers;
no-chunk n; dropped; unmatched; hook ns". The line says: bounds, "potential" is not a violation.

## 5. Both halves
L0 direct runs: hook at `send.rs::prepare` (772), thread-local list as count.rs `l0_laid`, joined to the flight at the two flight sites
(`send_late`, `execute_own_marked`) as `l0_flight` does; chunk id from the ring-book span (unknown chunk = rung 1-3 only, counted "no chunk").
Lane-thread snapshot copies (audit rows 4/6; VICTORY_THIN async submit, queue.rs / behind.rs): hook at `copy_stale` / `update_free`
(shadow.rs ~7804-7918), recording the submit-call seq it serves and copy_start_t / copy_end_t. Start after a done signal for the SAME
submission = rung 3+ (audit "told done before copy"); end before any done = rung 1. SEND_OWN carded snapshot kept to its fence =
rung 1 by (a); non-carded copies get their own row.

## 6. Cost model, no frame-ms distortion
Hook, off: one bool. On: Instant::now (~25 ns) + slot store, NO lock on the title thread (try_lock, a busy look skipped and counted, as
PACE_COUNT P1-1). All joins (rungs, relevance table) run only in the once-per-second print on the logging thread. Ring-book hooks
reuse existing hook data; ringbook `check` mode and VICTORY_REFRESH_CHECK stay OFF; no per-draw logging (the 313 ms/frame count had
heavy diagnostics on). Level 1 adds no GPU work. Budget under 5 us/frame (GUESS); the line prints its own hook ns; verify by a paired
A/B (off vs on, frame ms within noise). Measured run: lock gate, no builds. Level 2 is a second run, only after level 1 reads sane.

## 7. Tests (constructed timelines, count.rs style; each rung has a case that MUST FAIL)
a. read before done -> rung 1. Must fail: same timeline with done first must not be rung 1.
b. relevant fence told after land -> rung 2. Must fail: a flip tick before land makes it NOT rung 2.
c. origin token before land, chunk untouched -> rung 3, `confirmed` = 0. Must fail: counted confirmed.
d. done before read + give-back in between, no write -> rung 4; plus a journal write in (d, r) -> rung 5. Must fail: a write before d or
   after r gives rung 5.
e. a NOT-relevant signal (Origin with covers < n) before the read + a write: must NOT give rung 5; a relevant done after the read + write
   after r: no rung 5.
f. off path changes no counter and no title-visible value (`done_ladder_off_changes_nothing`).
g. lane copy started after a same-submission done -> rung 3; started and finished before it -> rung 1.
h. never blocks: busy look skipped and counted (panics if `landed()` is called).
Run `python -I tools/check.py <worktree> --base C` through the lock; quote its WORKBOARD line.

## 8. User additions (binding, 12-02 review)
Four outcomes per source read, each its OWN counter in the line (they refine rungs 2-5; rung 1 stays "read before any done"):
- A PROVEN SAFE: consuming fence retires before the relevant done signal (= rung 2).
- B POTENTIAL VIOLATION: relevant done precedes fence retirement (= rung 3, upper-bound read time).
- C CONFIRMED VIOLATION: the actual source read BEGAN after the relevant done. Needs an independently established read start (sec 9);
  a completion marker never gives it. C is UNKNOWN unless sec 9 finds such a source (never 0 by default). Sec 9 overrides sec 2.
- D CONFIRMED HAZARDOUS REUSE: title reuses (give-back/take or write) the source after done and before consumption (= rung 5).
UNKNOWN rule: a counter whose evidence is absent prints `UNKNOWN(n)`, n = cases it could not judge; never a bare 0. Causes, each with
its own n: no read marker for that path (C at level 1, all lane copies without marker); done signal not shown relevant (A-D judged
only against a signal with covers == n; else all four print UNKNOWN(n) and the line says "relevant: none found"); source with no ring
chunk id (D); path the hooks cannot see (copies not hooked: counted by a census of submissions vs hooked copies, difference printed).
Line shape: "A=12034 B=UNKNOWN(310) C=UNKNOWN(310) D=0 of 1544 judged-by-write-watch/ UNKNOWN(n)". D may print 0 only when ring book and
write watch both covered that copy. Test: a copy with no marker must print C=UNKNOWN, not 0 (must fail if it prints 0).
Change-nothing guarantee: (1) no pacing code touched: frame throttle stays at the launch level (PACE_COUNT only reads), no flip/gate
phases, no hold, no changed return or token. (2) Hooks only read/store into our own rings; none takes a lock the title or lane holds,
none waits; fence/origin hooks sit AFTER the value is decided, so when the title is told done cannot move. (3) Level 2 markers are
appended in our own command stream AFTER the copy, never a wait, never a barrier on the source, never changing the copy's source
or length; the slab is read on the host at landing time that already happens. Level 0 and 1 add no GPU command. (4) No snapshot,
recheck, ownership or ring-book state is written; ring book is read-only here. Verified by test f plus a run check: the paired
off/on run shows identical submit count, bytes copied, and token sequence.
Run plan: ONE launch, shop spot (as 190231), throttle level 0, the 190231 switch set (UB=0, L0, GPU_RO_LEAVES=1, PACE_COUNT=1)
plus VICTORY_DONE_LADDER=1 (level 1; level 2 only as a second launch if C stays UNKNOWN). Lock gate first, no builds, stop run once
the line has settled (STOP-RUN). Reading: "premature completion widespread" = B large share of judged (say over a few percent of
copies/MB) with a relevant K found, especially with D > 0 (C > 0 at level 2). "Absent" = A is all judged copies, B = 0, D = 0, AND
the line shows no UNKNOWN for the relevant kind and path coverage is full. Anything with UNKNOWN > 0 is "not shown", neither.

## 9. Review amendments (binding, 12-02; override sec 2, 4, 6, 8 where they conflict)
1. Marker semantics. A marker AFTER the copy bounds when consumption FINISHED (upper bound), never when it BEGAN. Classes: completion
   marker (or consuming fence) before the relevant done = PROVEN SAFE (A); done before the completion marker = POTENTIAL only (B),
   NEVER promoted to confirmed; done before an INDEPENDENTLY established read start = CONFIRMED (C); ordering not establishable =
   UNKNOWN. A marker BEFORE the copy proves only that the copy had not begun when the marker executed (a lower bound on start: start >=
   marker time); it says nothing about when it began, so done-before-that-marker proves nothing either. Nothing we place can show read
   START, so C stays UNKNOWN BY CONSTRUCTION in this experiment. (H_Lim not claimed: I_Lim/U_Lim; a copy-start timestamp from a PIX/driver
   counter or a title-side canary that reads the destination mid-copy is an untried route, U_Lim.) The ladder therefore resolves A, B, D and
   leaves C = UNKNOWN(all). D (reuse after done, before consumption end) is judged by ring-book/write-watch events against the same
   done signal, ordered by VALUES (below), not by the marker; it is confirmed only if the write is shown after done AND before the
   consuming fence retired (fence retire = consumption finished bound, so a write in that window cannot be proven after the read began:
   D then means "write between done and the finish bound", labelled "may have preceded the read" unless the copy is a snapshot-free live read
   whose start is later than done by value order; else D = POTENTIAL-WRITE, own sub-counter).
2. Clock. No cross-domain time compare. Order by VALUES: every signal and marker carries a CPU-side sequence number from one
   atomic counter (`ladder_seq`, fetch_add at the hook) and, for GPU markers, the marker's own value (group id) read back at landing;
   a marker is "before" a done signal only if its readback value was visible at landing and the landing preceded the done hook
   (fence retire is the order carrier: marker M is covered by fence F; done signal after F's landing). Timestamps (ns) print for human
   reading only and are never used for a verdict. If a pair cannot be ordered by seq/fence value = UNKNOWN.
3. Overhead (not "non-perturbing"): CPU per hook ~25 ns now() + seq fetch_add ~10-20 ns + slot store (GUESS), ~6-10 hooks per frame
   plus one per copy group; fence-read hook is per title poll (store on change only). Memory: 6 rings x 256 slots x 32 B ~ 48 KB, readback
   slab 4 KB-64 KB. GPU: one 4 B write per copy group (level 2 only), a command per group (GUESS ~0.3-1 us record, GPU cost below
   measurement noise unverified). Cache/atomic traffic on shared lines is a perturbation to be measured. Check: paired off/on in the same
   spot and build: submit count, bytes copied, token sequence identical (change-nothing), AND frame ms mean/p99 on vs off; verdict
   void if on-run frame ms is more than 3 percent above off (GUESS threshold; fix at build).
4. Denominators. Every counter prints "n of D": D = copies in the window; judged J = copies with a hooked path AND a relevant signal AND a
   resolved ordering; not judged = D - J split by reason (no hook path, no relevant signal, no chunk id, unorderable, ring dropped).
   Example: "A=9120/9800 B=410/9800 D=0/9800 C=UNKNOWN(9800) unjudged: no-path 120, no-relevant 0, no-chunk 160, unorderable 0, dropped 0".
5. Thresholds, fixed before launch. Coverage X = J/D >= 90 percent of copies AND >= 90 percent of MB (a few big copies can hide in the
   count; rationale: leaves under 10 percent for drops/transient paths, a hazard hidden there is bounded and named). Scene named in verdict.
   - ABSENT in the measured workload (scene S): B+D = 0 judged, coverage >= X, zero-copy opened (L0 run bytes > 0), orderings established.
     It says nothing about other scenes (the road).
   - WIDESPREAD: B (or D, or C if ever established) above Y = 1 percent of judged copies or above 1 percent of judged MB, with a relevant
     K found. (1 percent: at ~10k copies/s a 1 percent B is 100 copies/s; one title-visible tear needs only one, so Y is a flag, not safe.)
     Any D > 0 with coverage >= X is reported by itself as hazardous reuse regardless of Y.
   - INCONCLUSIVE: coverage < X, zero-copy did not open, relevant kind not found, orderings not establishable, or on-run frame ms void
     (item 3). Anything between 0 and Y is "present, small", reported with counts, no verdict word.
6. Separate experiment: own build (branch off max/count-launch with only PACE_COUNT + GPU_RO_LEAVES + this count), own launch; NOT
   combined with the copy census (COPY-CENSUS-1) or the settle-wait count, so each finding is attributable. Sec 8 "plus this count" means
   plus the 190231 set, nothing else.

## Reading it
All copies rung 1-2, relevant K found, uncovers = 0 -> existing sync governs reuse; plan the snapshot-free DMA path and a paired A/B.
Rung 3 large, 4-5 zero -> unproven, build level 2. Any rung 5 -> a real console-contract hazard (I_Lim): snapshot/epoch stays, chunk and
kind say where. Limits: retrospective count (does not admit PB-18 (c)); "landed" is our line's mark; one scene proves nothing about others.
