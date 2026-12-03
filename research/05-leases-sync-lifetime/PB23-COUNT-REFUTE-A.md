# PB23-COUNT-REFUTE-A: refute of VICTORY_L0_REUSE_COUNT (lens A: contract and data loss), 12-02

Verdict: BUILD WITH CHANGES (as written the count watches the wrong event; do not build the fault-hook version).
Labels: KIT / CODE / MEASURED / EXA / GUESS. Tree: build-l0-reuse-count c651a290e, read only. Documents only; no build, run, subagent.
Sources: (1) code graph: graphify-code query used for the signal sinks (fence.rs signal() L231 is one sink; host.rs late_signal L6775,
queue.rs signal/signal2_x); line facts read in the worktree. (2) kit graph: queried once; it reached the frame-scheduling and frame-pacing
pages only and I did NOT read them (kit-related claims rest on docs/contracts CP-A2/A16/A25, GX-A10, which already cite the kit).
(3) Exa: skipped, no web fact needed (host Win32 behaviour is read in code).
Note: `VICTORY_L0_REUSE_COUNT` does not exist in the tree (0 hits); this refutes the proposal text in PB23-TITLE-SYNC-1.md.

## Answers
1. Is the "title write into a ring range" observable when it happens? NO (CODE). The proposal hooks the write-fault path
   (throttle/probe.rs `wrote`, called at watch.rs:7442 and 7564). That path fires only for guarded VIEW blocks. L0 heaps open only on
   the 32-bit private reservation (PB-11), and private runs "carry no guards, nothing promotes them to read-only" (watch.rs:800-807).
   CARD-CANARY-1 L73-76 (MEASURED): CPU stores into the opened span are named by the WRITE WATCH, not a fault. So the hook never fires
   for exactly this memory; the count would read 0 and look like "no hazard".
   The write watch is past tense: `kernel_written_in` (watch.rs:711) calls GetWriteWatch with RESET at each ask (ask_once in
   Host::submit). We learn "page dirty since the previous ask", no time stamp, at the next ask (for a later flight G).
2. Misattribution (CODE reasoning, not measured):
   - FALSE POSITIVE: write after F executed, learned while F is still "pending" (pending clears at card_done / landing, later than the
     card's real read). Counted as a hazard though legal (CP-A25 freedom: after every reader has read, the title may replace).
   - FALSE NEGATIVE: write before F executed, learned at ask(G) after F landed. F is no longer pending, so the real contamination
     (CARD-CANARY-1 case A) is not counted. Likely the common case when the card runs F late and the next ask comes after it.
   - Granularity: write watch is page-sized (4 KiB), the probe uses 64 KiB blocks; a neighbouring slot in the same page/block counts.
   - A write after F's record but before F's own ask is indistinguishable from F's epoch (the ask resets the bits).
3. A/B/C are exhaustive only by priority (A, else B, else C), not by cause; a title using both a fence and the flip lands in A and hides B.
   "told" per kind: fence value / Signal / bottom-of-pipe label write: told at relay_land/settle (host.rs:10504, 11246) AND at once when the
   line is empty (queue.rs:777-800, fence::signal direct). The proposal hooks the first two only, so told_flight misses the direct path
   and other sinks (DirectStorage, query resolve, timestamp, CopyPageMappings; events via set_event_on_completion fence.rs:95; title
   polling GetCompletedValue). Flip/origin tick: a clock counter with no landing condition (frame.rs wait; CP-A16 VIOLATES at level 0,
   CP.md L137). A signal on another queue says nothing about the L0 flight's queue.
4. Off = byte-identical? Yes if gated like probe::on (cached OnceLock load) and no per-flight field, no frame-line text, no lock, no extra
   GetWriteWatch walk is added when off (proposal test 6 covers only the line).
5. Title-visible change? None if the count only reads. It becomes lossy if the observer asks the watch with RESET (steals the dirty bits,
   the title write is never sent). STOP-RUN is harness-side, not title-visible.

## Contract rules
- KEEPS (read-only count): CP-A25, MEM-7, SY-3, PB-6 (no signal moved).
- SILENT: when we may learn of ring reuse (no rule); frame-event faithfulness is CP-A16, already VIOLATED at level 0 by default; the
  count does not change it, so no sign-off is needed for the count itself.
- BREAKS if built carelessly: MEM-7 / PB-10 (RESET ask or consuming Journal entries loses a title write); PB-17 (extra walks per flush).

## P0 (fix before build)
P0-1 The hook cannot see the event. Sequence: title stores into a private run at t1; no fault; ask(G) at t2 names the page; the count logs
  nothing because probe::wrote never ran. Smallest fix: tag newly dirty pages of an L0 range at ask time (flags 0 or the Journal copy), with
  "flight pending" = fence not yet complete by GetCompletedValue at that instant (not card_done); call it "possible hazard, upper bound".
  Must-fail test: private run with an L0 heap record; store a byte; the hook must fire with no guard fault (the fault design fails this);
  a store after fence completion must not count.
P0-2 No ground truth, so attribution is guesswork. Smallest fix (diagnostics, sampled): at record keep a CPU copy of the L0 source range
  (the upload-snapshot control of CARD-CANARY-1); after F's fence completes read back the L1 destination and compare. Mismatch against the
  recorded epoch = measured contamination, no attribution needed; only then bucket by what was told.
  Must-fail: CARD-CANARY-1 case A recipe (rewrite between record and execute) must report 4096 mismatches; a no-rewrite run must report 0.

## P1
P1-1 Bucket A cannot mean "signal told too early". A signal told after the card ran F is true, and a write after it is legal. A>0 can only
  be stale pending or an ordering bug, indistinguishable, yet the proposal makes A>0 a STOP-RUN. Fix: pending from real fence completion;
  A = "legal reuse or stale"; stop only on measured mismatch (P0-2). Must-fail: write after a truthful signal gives hazard 0 (proposal test 1
  expects A=1 and would bless the wrong reading).
P1-2 told_flight from the single sink (fence.rs signal L231 and the set_event path), per queue/fence, not relay_land/settle only.
  Must-fail: the line-empty direct signal must advance told_flight.
P1-3 Never RESET. Must-fail: title store, count runs, then the normal refresh still names the page (MEM-7 / PB-10 conformance).

## P2
P2-1 Log lag (ask time minus fence completion) per flight so the miss rate is visible. P2-2 Use 4 KiB overlap, not 64 KiB blocks.
P2-3 Replace B/C priority buckets with "frame tick handed since F's present: yes/no" printed beside the measured mismatch.

## Tried and could not break
- Off path: probe-style OnceLock gating gives one load; frame line, queue and signals unchanged (CODE).
- The claim that Signal/label are told after the card ran (host.rs:10504-10511 relay_land) holds on the paths I read.
- Proposal tests 4 and 5 (outside range, cleared before write) are sound, but test bookkeeping only.

## Not checked
Real record-to-execute lag; how often ask(G) runs after F lands; WaitX, Wait32BitValueX; the kit pages themselves.
