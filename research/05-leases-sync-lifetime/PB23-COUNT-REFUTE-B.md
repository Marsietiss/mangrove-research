# PB23-COUNT-REFUTE-B: cost, evidence, can the tests fail (lens B, 12-02, documents only)

Labels: KIT / CODE / MEASURED / EXA / GUESS. Tree build-l0-reuse-count c651a290e (read-only); paths under crates/victory-gpu/src.
Sources, per source: code graph used once (query_graph; too broad to settle anything, it listed watch.rs guard and
kernel-write nodes, then I read the files). Kit graph NOT used: kit claims come from MAX-THROTTLE-1 (an earlier kit read),
not re-read now. Exa NOT used: the questions are about our own hooks and logs, no outside fact was needed.

## VERDICT: BUILD WITH CHANGES
The A/B/C bookkeeping is sound. The proposed HOOK and the planned in-game READING are not.

## P0-1: the hook is blind on exactly the memory L0 reads (a zero would be false)  [CODE]
Sequence: PB23-TITLE-SYNC-1 hooks "the write-fault path THROTTLE_PROBE already hooks". That is `throttle::probe::wrote`, called
from the SEH handler (`watch.rs:7442`, `:7564`) only for a title write that faults on a guarded block or is stored beside its
guard. L0 needs "private, unguarded title memory" (`shadow.rs:993-1005`: memory under write guards is not eligible;
`l0_watch_probe` `shadow.rs:1292`: the span is MEM_WRITE_WATCH). A store to write-watched memory raises no fault. probe.rs head
says it: "What the kernel's write watch sees (no fault) is not counted." So A=B=C=0 in game whatever the title does, at every
throttle level, and "B falls to 0 under writer_n" would read as success on a counter that cannot see the event.
Smallest fix: do not count at write time. For each pending flight, at card_done (`host.rs` ~9904) ask the kernel write watch
over its exact run ranges with flags 0 (no reset) and bucket the flight. That means "written between record and card_done",
an UPPER bound (the card read lies inside that window; it cannot be placed exactly). Caveat: the refresh at record N+1 resets
the watch, so a hit can be lost when N+1 is prepared before F's card_done; log that as UNKNOWN (bucket D), not C.
Must-fail test (real watch, no mock): VirtualAlloc a MEM_WRITE_WATCH block, record flight F over [lo,hi), store one dword
inside, run card_done: expect hit=1; store outside: 0. The note's design fails this by construction (no fault, no count).

## P0-2: "B falls to 0 under writer_n" is true by construction, and writer_n does not wait for L0  [CODE]
- B is "a tick was handed out after F's present". Levels 3/4 (`throttle.rs:606-627`, `origin_wait_for` `:366`) hold the origin
  tick until the frame's WRITER flights landed. A flight the throttle waits for cannot be followed by an early tick, so B=0
  is the throttle's definition, not a finding about the title or L0.
- An L0 flight only READS title memory. "Writer" = lands title writes (`host.rs:4335`; board 12:37: "read-only tail keeps
  flying"). writer_n does not wait for L0 flights at all; B stays > 0 for them whenever the read-only tail is long, with correct
  pacing, and falls only if every frame ends with a writer flight (board 12:37 RISK: writer == gate, no speed kept).
- Wrong both ways: B>0 under writer_n would be read "title ignores the frame bound" (note l.63) when it is only the read-only tail;
  B=0 would be read "pacing is the cause" while the title is simply slowed.
- Same shape as the stretch result on the board (12:00: gate CLEAN at 45.8-47.1 ms, origin held ~43 ms/frame, vs flip-only
  36.5-38.3 ms): holding the title helps; it does not say which hazard. MEASURED cost of that hold is ~8-10 ms/frame, about 20x
  the 0.42-0.49 ms L0 saves (ZEROCOPY-EPOCH-1 cost anchor), so a gate to keep L0 direct is a loss. writer_n for PB-23 was
  never judged (board 2600).
Smallest fix: make the question causal and on the right flights. Add want=readers (origin waits until flights that READ L0
ranges have landed) as the arm; compare 0 vs readers on the flight-level hit count (P0-1) AND the user's eye on the quilt.
Must-fail test: fake timeline of read-only flights: writer_n must still return early (hit possible), readers must not. If writer_n
cannot be made to fail that test, the arm is not the arm.

## P1-1: cost: the hook is the 20-50 ms/frame one  [MEASURED + CODE]
- MEASURED (board 12:34, 12:39): THROTTLE_PROBE=1 cost 20-50 ms/frame at ~466 title write-opens/frame (50-59 ms vs 38
  accounted); launcher forced it to 0. Per call `probe::wrote` scans every flight in the air (`probe.rs:145-175`, binary
  search per entry, up to 4096 kept, up to 256 flights at cap 256) under a Mutex that the record side (`probe.rs:118`: sorts
  and joins blocks per flight, called at `host.rs:10771-10774` in the line-lock code) also takes.
- At ~130 L0 runs and 3.9 MB per frame the DATA is small; the cost is the per-write scan and the lock, not the bytes.
- The P0-1 fix costs up to 130 write-watch askings per frame; MEASURED elsewhere, askings cost 3.74 ms/frame (board 14:29,
  LOW_PRIVATE_WATCH parked), 8x what L0 saves. So the count is never left on; ms from a count run is void. Slowing the title
  20-50 ms/frame also moves what is counted (A/B/C depend on how far the card lags): Heisenberg is real here.
Smallest fix: sample, 8 flights per frame (every 16th), coarse ranges. Must-fail: overhead test with 130 synthetic runs must
stay under 0.5 ms/frame; a build that scans everything fails it.

## P1-2: block granularity gives false hits  [CODE]
`probe.rs` BLOCK = 64 KiB. The ring is one 27 MiB heap (432 blocks) rewritten every frame; nearly every write shares a block
with some pending run. Use exact [lo,hi) per run (page at worst). Must-fail: write 1 byte in the same 64 KiB block, outside
every run: all zero. (Note test 4 "outside every pending range" passes with blocks unless the outside write is placed in a block
that holds a run; require that placement.)

## P1-3: the test list can pass if the claim is false  [CODE]
The six unit tests feed the counter by hand; none has a real store through the hook. Needed positive controls: (A) real store
after Late::Signal for F applied -> A=1; (B) real store after a tick handed post-present, no signal -> B=1; (C) real store,
neither -> C=1; each through the write-watch path (P0-1) AND through a guarded SEH block, same bucket. Negative control:
a store of identical bytes is counted apart ("silent rewrite"), since a hazard needs different bytes. Test 6 (frame line
identical) must be a diff of the formatted line off vs on, not a code read.

## P1-4: A cannot fire on a normal path; B vs C is near-constant  [CODE + GUESS]
All title-visible signals are late (`host.rs` relay_land 10504, settle 11246: after the card ran F), so A > 0 means an
ordering bug (a good tripwire, but one-sided). With a clock origin and one frame of lag, a tick since F's present is almost
always true: B ~ 100% and C rare at level 0 (GUESS). "B>0 at 0" then carries no information; the flight-level hit rate does.

## P2: scene, run
- ONE scene, ONE run: stretch shop front, one ring, FG off. Nothing covers interiors, loading, or heap re-creation.
- Run needs: phases 0 then readers/gate, COUNT build, about 60 s each (~3 min); lines: the new count line (hits by bucket,
  UNKNOWN, sampled flights) one per second, throttle line (held ms, give-ups 0), the L0_DMA line (130 runs, 3.9 MB, proves
  L0 on), `tables asked`. The answer shows 10 s after each flip. User eye on the quilt in the same phases decides PB-23.
- STOP-RUN when the gate phase still shows hits > 0 (arm not holding) or hits == 0 in both phases (hook blind again).
- Economic ceiling: the whole experiment is worth 0.45 ms. One run, then decide; a snapshot stays the default.

## What I tried and could not break
- Bucket order (A before B before C) and the "pending until card_done" life are consistent with relay_land/settle (CODE;
  traced only to the landing points, not DirectStorage, query resolves, CopyPageMappings).
- Late-signal rule (SY-3, CP-A25) matches the host.rs doc at 3985-4020; no early signal found.
- `frame_wait` wiring matches the note's description.
- Not checked: kit text itself (taken from MAX-THROTTLE-1); real record-to-execution lag (no run).
