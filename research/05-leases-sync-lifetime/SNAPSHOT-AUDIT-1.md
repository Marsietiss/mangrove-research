# SNAPSHOT-AUDIT-1: does our snapshot path comply with the amended PB-18?
Read-only audit, worktree build-substrate-wire (3a9e4315f), 12-02. Labels: CODE (file:line, crates\victory-gpu\src\),
MEASURED (log line; none read in this audit), GUESS. Sources: code graph snapshot is behind HEAD, so lines were read in
the worktree; kit graph not needed (the contract fixes the epoch as CP-A25 "what the title wrote before the call");
Exa used once for GetWriteWatch RESET semantics (MS Learn page, no statement on concurrent writers found: UNVERIFIED).

## The route (what "the snapshot path" is in code)
Two hops. Hop 1: title bytes into the persistent CPU-side mirror: Batch::refresh_front (host.rs:15541) -> Shadow::update
(shadow.rs:7644) -> update_free: ask (watch::writes, GetWriteWatch+RESET, watch.rs:727) then copy_stale/take (7808-7814).
Hop 2: mirror ranges into submission-private upload memory: card_take/card_before -> send::take/prepare (send.rs:772,870),
kept in CardPlan.sends, given back only in card_done (host.rs:10002). The card copies hop-2 memory (send.rs:920).
Live-read routes beside it: L0 direct runs (send.rs:926-947), non-carded copies (the mirror buffer itself), in-place copies.

## Table
| # | Requirement | Status | Evidence |
|---|---|---|---|
| 1 | Detection armed before first byte copied | COMPLIES for watched/guarded memory; VIOLATES for unwatched | CODE shadow.rs:7808 asks (reset) before 7814 copy_stale; guards fallback watch.rs:1973. Unwatched: shadow.rs:7824-7830 sets NOT_WATCHED and copies whole with no detection at all |
| 2 | Overlapping writes (incl. in progress) reliably detected | VIOLATES | No ask after the copy: nothing in copy_stale (7896-7918) or update_free (7804-7834) reads the watch again; refresh_check (7845) is diagnostic, off unless VICTORY_REFRESH_CHECK=1. A write after the reset lands in the NEXT asking, i.e. the next submission |
| 3 | Detect/recheck synchronized | UNVERIFIED (reset sharing OK, recheck missing) | CODE: only funnel for GetWriteWatch is watch.rs:727 (grep: other uses are tests/autotrim diagnostics); every reset is noted in the journal with its asking number (watch.rs:362 note_found), so another consumer's reset is not lost. Concurrent-writer atomicity of RESET itself: UNVERIFIED (docs silent) |
| 4 | Snapshot is the intended epoch | VIOLATION class in the default launch; consistent-epoch-unproven (SILENT) when sync | See below |
| 5 | Private snapshot kept to the consuming fence | COMPLIES for carded copies with SEND_OWN on; VIOLATES for the rest | CODE host.rs:10002 give_back only in card_done; test send.rs:1194 "no pool until its fence". Not covered: VICTORY_SEND_OWN=0 (send.rs:27; flights then read the mirror), non-carded copies (no hop 2), L0 direct runs (live) |
| 6 | Newer bytes never substituted | VIOLATES for non-carded copies and for the L0 re-send; COMPLIES for carded+own | non-carded: update_around (shadow.rs:7681) leaves out only shader-write ranges (pending, held_in), not ranges an earlier flight reads (CODE; that the buffer is the flight's source is inferred from Shadow::new(buffer,data) shadow.rs:6033: GUESS on how many buffers are non-carded). L0: see row 7 |
| 7 | No epoch-based live DMA | COMPLIES for epoch/ownership grounds; VIOLATES PB-15/PB-18(b) on GPU-RO grounds | worktree has no ring book (grep RING_BOOK: none). l0_run_allowed (shadow.rs:1633) admits on GPU-RO alone; l0_epoch_class (1671) default off |

## Row 4 in detail (copy relative to the submit call)
- Sync route (ExecuteCommandLists -> queue.rs:575 execute -> submit_cut/execute_late -> send_late host.rs:10930 -> submit 11729):
  refresh and take run inside the title's call, but the arm is the previous asking (journal is continuous), not a stamp taken
  at call entry (queue.rs:587 calls only descriptor::title_submitted). A write by another title thread during the call is
  copied and passes: consistent, epoch unproven (SILENT), never reported as proven.
- Default launch: Play-VIctory.cmd:33 sets VICTORY_THIN=1; list::thin::wanted (list/thin.rs:58) makes queue/behind.rs:1036 on(),
  so execute() -> behind::submit (queue.rs:588; behind.rs:1125) only queues a Job; Job::Run runs host.execute_late on the
  lane thread (behind.rs:854/866), i.e. refresh_front + take after the call returned. The same holds for lists held at a wait
  and released later (queue.rs:386). A title write after return and before the lane's ask is copied as the epoch: VIOLATION
  (CODE; whether it happens in play: no count exists = U_Lim).
- Sequence: T1 (title) ExecuteCommandLists(list A reads ring slot S) returns; T1 rewrites S for list B; T2 (lane) refresh asks,
  S page reported written, copies B's bytes into mirror, take copies them into the flight memory; flight A reads B's bytes.
  No refuse, no counter. (GUESS: needs the title to reuse a slot inside one lane latency; the contract says this is the case
  that is counted as violation, "fail loud".)

## Row 1-3 in detail (the missing recheck)
Sequence for row 2: T2 resets page P (ask), starts copying P; T1 stores the second half of a two-store update after the reset;
T2 copies a torn P; take puts it in the flight memory; the write is reported by the NEXT asking, so the mirror heals for a
later flight but flight A already carries the torn bytes. Order required by PB-18 is arm, copy, ask-again, refuse/rebuild; code
has arm, copy only. Pages the watch cannot see: view memory uses guards (watch.rs:1973, publish bits 2006), reported through
the same path; in-place copies return 0 from update (shadow.rs:7646) and the card reads title memory live (not a snapshot,
I_Lim, out of this audit's scope but a live read with no protection).

## L0 and fallbacks
- L0 direct runs (VICTORY_LOW_L0_DMA=1 only, shadow.rs:1048; send.rs:798 -> card_l0_dma_allows shadow.rs:8400): the card reads title
  memory at execution. Admission = GPU-RO + inside span + !changes_only (l0_run_allowed 1633). PB-18(b) says GPU-RO alone is
  not proof. VIOLATES while off-by-default switches are on (and MEASURED FAIL per the contract text, run 070512; not re-read).
- VICTORY_L0_EPOCH_CLASS=1 (default off, shadow.rs:1671): admits only l0.stable; the only caller of declare_l0_stable is a test
  (shadow.rs:13592), so with it on every run falls to the snapshot route: compliant only to the extent rows 1-6 are.
- L0 slot-gone at record (send.rs:946 -> shadow.rs:8370 card_l0_again): the run is NOT copied in this submission (earlier flight reads
  the card's old side) and is re-queued dirty; the next submission sends the mirror's bytes as of THAT refresh. If the title
  rewrote the source between, a newer epoch is shipped as the intended one. Counted only as L0_FALLBACK[L0_NO_SLOT]; no
  epoch-violation counter. VIOLATES the "fallback valid only while it can still produce THOSE bytes" rule (CODE).
- L0 layout-time fallback (heap gone at layout, send.rs:810-819): runs go into the same submission's snapshot copy: as row 1-6.
- VICTORY_L0_PROMPT failure (send.rs:910-915): direct runs stay in the main list (still live), not a snapshot.

## Ring book (branch max/ringbook, VICTORY_RING_BOOK=live; read via git show, not built)
Shadow::update_free (ringbook shadow.rs:7889) skips watch::writes for a range wholly inside a booked chunk and calls
copy_stale with ringbook::live_pages. It is a WATCH REPLACEMENT for the refresh into the mirror, not a live-DMA admission: the
card still reads hop-2 memory. The guards stay armed and a missed write is noted afterwards (watch.rs:7504 note_guard_write),
i.e. detection is post-hoc and the book is an observer whose coverage is not established (PB-18 (c) text). Status for rows 1-2
in that mode: UNVERIFIED; it also bypasses the arm-before-copy ask, so it cannot count as armed detection until the book is covered.

## Smallest fixes / counts that settle it
1. Row 2/3: after take_all in copy_stale, ask once more over [from,to) with writes_with(standing=false); any page newer than `now`
   = torn: re-take (bounded) else count and refuse the snapshot. Count first (cheap): pages found written by that second ask
   per frame; zero over a play session in both THIN=1 and THIN=0 settles row 2 as I_Lim-only.
2. Row 4: stamp the asking number at queue.rs:575 entry (title thread) and carry it in the Job; at refresh compare
   journal pages' asking > stamp in the submitted ranges; count "written between call and ask" (violation) and
   "written during sync call" (SILENT). Prevention needs capture before return (take on the title thread), which is the cost.
3. Row 6 non-carded: count copies with card None that a flight reads when a later refresh writes them (update_around 7681).
4. L0 re-send: count card_l0_again runs whose pages the journal shows written since the layout; any >0 = epoch substitution.
No MEASURED evidence was gathered; every VIOLATES above is CODE-derived, classes I_Lim (code order, scheduling), none H_Lim.

## RE-JUDGED 19:41 12-02 (MAX, after PB-18 option 2 + the event ladder, 8b0717364/60d33ed60)
- Row 2 (no second ask), row 5 (retention outside SEND_OWN), row 7 (L0 admits on GPU-RO alone): INTERNAL design violations = safety NOT PROVEN. Not console-contract violations unless a confirmed rung (read after the relevant done, or reuse after done before the read) is observed.
- Rows 4 and 6: legal unless a done signal for that submission reached the title before the copy/read; to be counted on the ladder.
- PACE_COUNT 'L0 runs in flight when a token for frame >= F+P was out' = POTENTIAL rung only (the card may already have read the source); and the token is a 'relevant done' only if the title keys ring reuse on it (not established).
