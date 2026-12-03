# S2-CAPTURE-REFUTE-B: independent refute of ZEROCOPY-S2-CAPTURE-1 (lens B: cost, evidence, can the tests fail)

Review sub-agent, NOT the author. Documents only: no build, no cargo, no test, no game run, no
commit, no push, no subagent. Target `ZEROCOPY-S2-CAPTURE-1.md` (50 lines) and its parent
`ZEROCOPY-ADAPTIVE-1.md` (S2 entry), read against `EPOCH-1-REFUTE-B.md` (the cost anchor),
`TRIM-1-REFUTE-B.md`, `CARD-CANARY-1.md`, `PB23-TITLE-SYNC-1.md` (quoted by the board),
`RING-PUTBACK-1.md` (quoted by the board), the live runs
`rel045-dev2-check/substrate/bvh-runs/20261202-085042*` (shop, ring count),
`20261202-094222*` (road, epoch class on) and `20261202-070512*` (shop, the L0 live run), and
the code at `work/build-substrate-wire` (HEAD `f3ba29f09` plus an uncommitted working tree,
+494/-2 lines, the `VICTORY_GPU_RO_LEAVES` build).

Labels: CODE = read in this worktree; MEASURED-HERE = a number read from the run logs on disk,
not re-taken; DESIGN = the target text; THEIRS = quoted from another note, not re-taken; KIT =
the console contract; GUESS = not known. Exa is NOT connected in this session (no web search);
no kit text is copied here.

Sources, in the required order. graphify-code (project `work/build-substrate-wire`, 21246
nodes): `query_graph` on "flight capture ... capture before reuse" returned the existing
capture machinery (`Flight`, `.card_record`, `.card_take`, `.card_done`, `flight_writes`), the
slot arena in `host/flight.rs`, `fence::signal`, and the `safecopy`/`lands` nodes; every site
below was then read in the worktree because the graph is a snapshot and its lines are stale.
graphify-notes: `EPOCH-1-REFUTE-B`, `TRIM-1-REFUTE-B`, `CARD-CANARY-1`, `S2-BUILD-1`,
`ZEROCOPY-EPOCH-1` are nodes and are the notes this review leans on. graphify-kit (GDKX
10.0.26100.9661): the memory-coherence section (`Memory coherence and access flags`) and
`XMemResumeWriteWatch` were read; the kit binds CPU-written, GPU-read memory to a flush/barrier
and says nothing about a source rewritten after a copy is recorded, nor about a host heap made
over title memory. KIT SILENT on the epoch and on the host heap API, as EPOCH-1-REFUTE-B found.

## VERDICT: DO NOT BUILD

Not tonight, and not as a frame-path mechanism at all. If the user insists the route stays
alive, the only admissible next step is **BUILD THE COUNT ONLY**: a diag switch that measures
capture submit-to-fence latency against the interval to the title's next write on the same
span, with no capture in any product path. The design as written does not have a measurable
frame case, does not have a fail-closed epoch check that is both timely and cheap, and its
"trim" half is already delivered by switches that exist.

The one thing this lens credits the design with, and it matters: unlike the trim (whose saving
was relay headroom), this saving is on the saturated prepare thread, so on paper it is frame
time. It is simply too small to see: 0.27 to 0.49 ms, below the 0.8 to 1.2 ms floor this
project already used to withdraw the L0 on/off A/B for the same 0.45 ms prize (board 09:5x).

---

## The measured base (MEASURED-HERE, three runs, same rig)

`20261202-070512` (shop, `LOW_L0_DMA=1`, `UNIFIED_BACK=0`, epoch class unset, the user's run):

- `19.6 to 21.0 fps, 47.7 to 50.9 ms/frame (25.5 to 28.8 preparing: copies 10.4 to 11.6 ms
  42.7 to 45.9 MB; 11.0 to 12.1 on the GPU; 9.0 to 10.1 copying back 0.7 to 1.0 MB)`.
- `L0_DMA per frame: 3.6 to 3.8 MB in 144 to 147 runs sent straight from the title's memory`.
- `bytes of submissions' own sent up per frame: 10.0 to 10.5 MB in 266 to 284 runs, 1.22 to
  1.39 ms taking them out of the CPU sides` (7.5 to 8.2 GB/s).

`20261202-085042` (shop, ring count on, `UNIFIED_BACK=0`, epoch class unset):

- `43.0 / 42.9 / 43.7 ms` per phase (board), a later line `20.8 fps, 48.1 ms/frame (24.8
  preparing: copies 10.8 ms 47.4 MB; 14.5 on the GPU; 8.8 copying back 1.0 MB)`.
- `L0_DMA per frame: 3.1 to 3.6 MB in 110 to 127 runs`.
- `bytes of submissions' own sent up per frame: 8.1 to 8.2 MB in 183 to 219 runs, 0.76 to
  0.92 ms` (8.8 to 10.7 GB/s).
- `L0_RING per frame`: fetch `139 to 141 pieces, 8.66 to 8.81 MB, 2.1 to 2.3 waits` (0.76 to
  0.80 ms whole, 0.40 to 0.42 scaled), landing `2.49 to 2.75 ms merging (summed over land
  threads)`, `0.00 to 0.01 MB put back`.
- `the relay per frame: 22.8 flights landed in 17.5 landings ... waited 24.5 ms for the card
  with nothing to land and 5.3 ms for fetches ... was 10.6 ms landing in all`.
- `submissions prepared by a thread of ours, per frame: 46.0 in 1.0 presents, 20.8 in the line
  ... that thread worked 45.9 ms; threads of the title waited 0.0 ms for room in the line,
  21.7 ms at presents`. The prepare thread is saturated against a 43 to 48 ms frame.
- `per wait 11.4 to 11.5 flights in the air`; `lists in the air peak 178.9 to 180.5`.

`20261202-094222` (road spot, `L0_EPOCH_CLASS=1`, `UNIFIED_BACK=0`, the "verification" run):

- `L0_DMA per frame: 0.0 MB in 0 runs sent straight` while `whole-buffer refused and per-run
  fallback tried 1 (1 opened ...)`. The class gate admits nothing, so **this road run contains
  no direct send at all**; it is the old CPU-copy path, not a zero-copy arm.
- `L0_RING per frame`: fetch `150 pieces 9.37 MB in 2.0 waits` (1.06 ms whole, 0.44 ms scaled,
  ring share 40%); landing `2.79 ms merging`, `0.02 to 0.06 MB put back`, ring byte share 98%.
- `12.2 to 20.3 fps, 49.4 to 82.0 ms/frame (27.8 to 46.8 preparing: copies 12.1 to 21.3 ms 50
  to 79 MB)`, `SEND_OWN 14.6 to 14.7 MB, 1.15 to 1.19 ms` (12.7 GB/s), `8.6 to 9.6 flights in
  the air per wait`.

So on this rig a frame is 43 to 50 ms (shop) and 49 to 82 ms (road), the prepare thread is the
constraint (45.9 ms of work), the GPU is 11 to 14.5 ms of it, and the ring is 3.1 to 3.8 MB of
direct sends a frame inside a 27 MiB per-run heap.

## 1. COST: the prize is the ring's CPU send copy and nothing else, 0.27 to 0.49 ms

S2 removes exactly one term from the frame: the CPU copy of the ring's direct bytes into the
submission's upload memory. At the measured SEND_OWN rates that is:

| run | ring direct bytes | rate | CPU copy removed |
|---|---|---|---|
| 070512 | 3.6 to 3.8 MB | 7.5 to 8.2 GB/s | 0.44 to 0.49 ms |
| 085042 | 3.1 to 3.6 MB | 8.8 to 10.7 GB/s | 0.29 to 0.39 ms |
| 094222 | 3.4 MB (not direct today) | 12.7 GB/s | 0.27 ms |

The design's 0.42 to 0.49 ms (from EPOCH-1-REFUTE-B, which used 070512) is the top of the
range; the honest range is 0.27 to 0.49 ms, about 0.6 to 1.1 percent of these frames. It is on
the saturated prepare thread, so on paper it is frame time, not relay headroom. It is still
below the 0.8 to 1.2 ms that two A/B pairs resolve on this project (PROJECT.md batch 11 floor
1.20 ms; harness floor 0.78 ms; board 09:5x withdrew the L0 on/off A/B on exactly this
arithmetic, "prize <= 0.45 ms is below what 2 pairs resolve"). S2 proposes the same 0.45 ms
with more machinery. Nothing in the design plans an A/B, and there is no way to show the win.

The costs S2 adds on the same thread: one extra command list (reset, one or more
`CopyBufferRegion`, close, execute) and a fence signal, on the order of 0.02 to 0.05 ms, plus a
cross-queue wait on the drawing queue at the consumer. Small against 0.45, but they are on the
same thread the design is trying to save.

**The trim half adds nothing.** The design says S2 carries value because its trim (no fetch, no
land, no compare for the ring) applies to the scratch. Both halves already exist:

- `memclass::leaves(Mode::ReadOnly, class) = class == GPU_RO` (CODE `memclass.rs:435-441`), so
  the shipped `unified_back=1/ro` already leaves GPU-RO ring pieces on the card, with no fetch
  and no land (board 09:2x TRIM PARK).
- For the `UNIFIED_BACK=0` arm (the user's head-fix config, and every substrate run above),
  `VICTORY_GPU_RO_LEAVES` (CODE, **uncommitted** working tree at `f3ba29f09`, +490 lines
  `shadow.rs`, wired at the declare, the land and the merge: `shadow.rs:1588, 6037, 8516,
  8714`) does the same per piece, which is the RING-PUTBACK data-loss fix as built.

So the design's "S2 + trim" is "S2 + a switch that exists", and the switch alone removes
1.06 ms of whole fetch wait (0.44 scaled), 2.79 ms of summed land CPU and the 0.02 to 0.06 MB
put-back, against S2's 0.27 to 0.49 ms. If the user's config is `unified_back=1`, S2's entire
marginal value is the 0.27 to 0.49 ms send copy. Either way, the value sentence in the design
double-counts work another switch already does.

**VRAM and depth are wrong, or the buffer is not new.** DESIGN says "27 MiB x ~2-4 flights =
~54-108 MB". MEASURED-HERE depth is 8.6 to 11.5 flights in the air per wait (13.1 in the
070512 note). A whole-span arena is therefore 230 to 310 MB; a per-piece arena at 8.66 to 9.37
MB a flight is 75 to 108 MB. But the tree already has the buffer: the send copies into
`self.memory.buffer`, a pooled upload buffer of at least 8 MiB, power of two, given back at
`card_done` (CODE `host/send.rs:157-182`, `542-566`, `host.rs:9842-9848`). If the capture
writes into that same memory, there is **zero new VRAM** and the lifetime discipline the design
calls "the same as the snapshot pool" is already the code. The design never looks at the send
path it is replacing, so it re-derives a scratch pool that exists.

**PCIe traffic is unchanged.** The send already reads those 3.4 MB over PCIe from the opened
heap (CODE `send.rs:573-581`); the capture reads the same bytes the same way. The saving is CPU
memory-read time only, not bus time.

## 2. P0: the demotion cannot be both timely and cheap, so "fail-closed" is not what the design says

The design's correctness rests on one sentence: "if the capture executed after a reuse
(mismatch), DEMOTE that region to S3 and count. Fail-closed." Epoch correctness here is a fact
about when the capture executed versus when the title wrote. There are only two places to learn
it, and each fails a different requirement:

1. **At the capture fence, before the consumer reads the scratch.** This needs a CPU wait on
   the capture fence plus a comparison of the scratch with the title's bytes at record. The
   comparison is a read of the title memory: a checksum of 3.4 MB at roughly 20 to 30 GB/s is
   0.11 to 0.17 ms (a read, not a copy), and the fence wait is at least the capture latency,
   which the design itself puts at 1 to 5 ms. Even at the optimistic end the wait alone is 2 to
   10 times the prize. To avoid the wait you would need the write watch to timestamp the
   title's stores, which it does not: it reports pages written since the last reset, with no
   time (CODE `watch.rs`; PB23-COUNT-REFUTE-A/B "past tense, no time stamp", THEIRS). And
   resetting it to narrow the window is what MEM-7/PB-10 forbids.

2. **At `card_done`.** Free (the landing already waits there), but the consumer has already
   read the scratch and the frame has already been presented with the wrong bytes. Demotion
   then protects the next frame, not this one. That is exactly the one-frame class the user
   calls flashing and the road quilt: the defect reaches the screen once per mismatch.

The design says "canary / sampled in-game", which is case 2 with a sample, so it is neither
timely nor complete: a mismatch rate under the sample rate never demotes at all. So S2 cannot
be fail-closed in the sense the project's rules require ("a test needs a case that must fail;
fail-closed" is a gate). What it can be is "best effort, sometimes wrong for one frame", which
is a different product decision and needs the user's word, not a switch default.

This is the finding that settles it rather than the size. The 0.45 ms is small; a correctness
claim that cannot be checked without paying more than it saves is the reason not to build.

## 3. (2) capture-before-reuse: plausible, unmeasured, and no run or line answers it

Is it measurable? Not with anything in the tree. What would answer it:

- the capture submit, the capture fence completion and the title's next write to the same span,
  all stamped, per span, in one diag line (count of spans where the write came first, and a
  histogram of the capture submit-to-fence latency);
- the title's next write has no timestamp today. The write watch names pages, past tense, per
  frame (MEASURED-HERE: `3447 4 KiB pages named written`, `3447` of them across the whole
  private watch); it cannot order a store against a fence. So the instrument has to be a CPU
  checksum of the span at record and again at the capture fence: the pair answers "did the
  title write first", at the cost in P0 above (a diag can afford it, a product cannot).

Is it likely? The design's 43 ms is the conservative interval, and the road quilt is evidence
FOR a short interval: L0 read a ring slot 1 to 2 flight latencies after record and saw newer
bytes (CARD-CANARY-1 case A, and the 070512 patchy road by the user's eye), so some slots are
reused within one frame. A prompt capture at 1 to 5 ms would have roughly a 10x margin against
43 ms. But "prompt" is not measured either: the copy queue is mostly idle (relay fetch waits
5.3 ms a frame) yet bursty, and a capture submitted at prepare can sit behind those fetches.
GUESS: likely on the shop, unknown on the road, where frames are 49 to 82 ms and the run is
heavier.

Which run answers it: none. `085042` and `070512` have no capture; `094222` has the class gate
on and therefore `L0_DMA 0.0 MB in 0 runs`, so a clean road picture there says only that the
old CPU path is clean, not that S2 is. The nearest existing evidence is CARD-CANARY-1 case A
(primitive, 4096/4096 mismatches, the rewrite's bytes reached the destination), which measures
the failure, not the fix.

## 4. (3) can the must-fails fail? Some, but the two that matter are missing or vacuous

- "Capture executed after a ring reuse => scratch holds newer epoch => consumer wrong (canary
  dest-vs-scratch-at-record). FAIL pins PB-18 for S2." **Can fail**, in the CARD-CANARY-1 case
  A shape: record, rewrite, submit, fence, compare. But the production path has no seam to
  inject the rewrite and the design names none, and the canary is "sampled in-game", so the
  in-game version can pass while never firing. Needs a test seam (a launch switch that delays
  the capture) and a real card buffer, as RING-PUTBACK-REFUTE-B demanded for the same reason.
- "Scratch handed out again before the consuming fence." **Can fail** with a pure pool test, if
  the pool is named. The design says "a pool ... same discipline as the snapshot pool" but the
  real buffer is `send::Own` with `give_back` at `card_done` (CODE). With that buffer the test
  is on the existing pool, and the must-fail must drive the early `give_back`, not a parallel
  test pool.
- "Capture not prompt (deferred) => PB-23 violation (the canary)." Same test as the first.
- "Off => old path byte-identical." A control, not a must-fail; fine, and easy.
- "Demotion: a mismatch demotes to S3 and the road stays clean." **Cannot fail** on a sampled
  canary, and is false for the frame in which the mismatch happened (P0 above), so as worded it
  is a test that will pass while the defect ships.
- **Missing (P1): the consumer-before-capture-fence race.** The capture is on the copy queue,
  the consumer on the drawing queue. Nothing in the design says the drawing queue waits the
  capture fence, and there is no must-fail for it. This is the likeliest failure of any
  cross-queue design and the gate as written would not see it.
- **Missing (P1): "the capture ran".** `094222` is the precedent: a clean road run with
  `L0_DMA 0.0 MB in 0 runs` proves nothing about the path it is supposed to verify. Every
  canary run must assert the capture executed (opened, executed, pieces > 0).
- **Missing: a positive control under load.** A prompt capture with no rewrite must deliver the
  record-time bytes on a busy copy queue (not only in a quiet rig), and a span the title does
  rewrite must be caught. CARD-CANARY-1 has the second; neither has the first.

## 5. (4) is S2 worth building tonight? No, and "S3 + unified_back" is not "zero copy ready"

What the alternative actually is:

- On this tree, with `VICTORY_L0_EPOCH_CLASS=1` and no `declare_l0_stable` caller (CODE
  `shadow.rs:8105`, only a test calls it), **no mutable source goes direct at all**:
  `094222` is that state (`L0_DMA 0.0 MB in 0 runs`). S3 is therefore not a stage to build: it
  is the old CPU copy path, which is already the default under the class gate.
- The honest config tonight is `EPOCH_CLASS=1` plus `unified_back=1/ro` (return path left on
  the card) or `GPU_RO_LEAVES=1` for the `UNIFIED_BACK=0` arm (the RING-PUTBACK fix, built,
  uncommitted, needs its review and a run). Both are correctness, not speed, and both are
  already written.
- Calling that "zero copy ready" would be false twice over: S2 is itself a copy (GPU side),
  and S3 is a copy. The board already records the impossibility (PB-18/PB-23: a mutable ring
  cannot be both safe and zero-copy on a deferred host). S2 is the best available compromise,
  and it is not zero copy. The user should be told in those words, not in a new switch name.

What the night should buy instead: the uncommitted `GPU_RO_LEAVES` fix reviewed and run (it
removes a confirmed data loss, 0.02 to 0.06 MB a frame of older bytes over newer title writes,
and 1.06 ms of whole fetch wait plus 2.79 ms of summed land CPU), not a capture path whose
prize cannot be measured and whose gate cannot be checked.

## Findings, ranked

- **P0-1 (cost):** the prize is the ring's CPU send copy, 0.27 to 0.49 ms (table above), below
  the 0.8 to 1.2 ms the project resolves, and below the same 0.45 ms that already withdrew the
  L0 A/B. The trim half adds nothing over `unified_back=1/ro` or the built `GPU_RO_LEAVES`.
  *Smallest fix:* restate the value as "0.27 to 0.49 ms of the prepare thread's copy, in the
  `UNIFIED_BACK=0` arm, unmeasurable at this noise floor"; delete the trim from S2's value;
  make the claim correctness, not speed, if it is kept at all.
- **P0-2 (evidence / can the test fail):** the demotion is late (wrong frame presented) or
  costly (a 0.11 to 0.17 ms checksum plus a fence wait of at least the 1 to 5 ms capture
  latency), so "fail-closed" is false as written and no in-game test can show it true at a cost
  under the prize. *Smallest fix:* choose one, cost it in ms on the prepare thread, and write
  the must-fail that a mismatched capture is caught BEFORE the consumer (a test that waits),
  plus its positive control.
- **P1-1 (missing must-fails):** no consumer-before-capture-fence test; no "capture ran"
  positive control (the `094222` vacuous-clean precedent). *Smallest fix:* add both; require
  `capture executed > 0` in every canary run.
- **P1-2 (numbers):** flights in the air 8.6 to 11.5, not 2 to 4, so 75 to 310 MB if a new
  arena; 0 new VRAM if the scratch is `send::Own` (CODE). *Smallest fix:* name the buffer and
  give the real depth.
- **P1-3 (sampling):** "canary / sampled in-game" with demotion never fires below the sample
  rate. *Smallest fix:* check every captured span or none; say so.
- **P2-1:** the design never looks at the send path it replaces (`Own::record`,
  `send.rs:542-600`), so it re-derives the pool, the lifetime and the copy site. Read it and
  cut the design in half.
- **P2-2:** the copy queue is not idle in bursts (relay fetch waits 5.3 ms a frame); the
  design's "idle-ish copy queue" needs the burst figure before the latency guess is credible.
- **P2-3:** a whole-span capture is 8x the needed bytes; capture only the sent runs
  (3.1 to 3.8 MB), which is what the design's own "eligible spans" should mean.
- **P2-4:** name collision: `S2` in `ZEROCOPY-ADAPTIVE-1` (GPU capture) is not `S2` in the
  handoff and `S2-BUILD-1.md` (the per-run L0 heap, `4edfb1651`). The note should say which.
- **P2-5:** `ZEROCOPY-EPOCH-1`'s "recheck before submit" was folded into the trim refute as
  redundant for a fully snapshotted set (TRIM-1-REFUTE-B P1-2). S2 reintroduces the same read
  as its canary under a new name; say that it is the same cost, not a new one.

## What I tried and could NOT break

- The ring domain: `l0_is_ring` admits the live per-run 27 MiB heap and the counters are
  non-zero in both shops runs (re-confirmed here from the logs), so the target set is real.
- The epoch gate as the safe baseline: `l0_epoch_permits` plus an empty declaration set is a
  closed door (`094222`: 0 direct runs), so "do nothing new" is genuinely safe today.
- The scratch lifetime if the scratch is the existing `Own` memory: `give_back` at
  `card_done` is stronger than "never refresh while the flight is active" (CODE,
  `send.rs:175-182`), so that discipline adds no work.
- The consumer ordering itself: the tree has the fence and the copy queue the cross-queue wait
  needs (`fence.rs` signal, `queue.rs`), so a correct wait is implementable; the defect is
  that the design does not say it and does not test it.
- The primitive: CARD-CANARY-1 case A already shows the failure can be produced and detected on
  this 5080, and its upload-snapshot control is sound, so a must-fail for S2 is constructible.
- The conservatism of the 43 ms interval: the road quilt supports a short interval, so the
  design is not overstating its risk here.
- The PCIe traffic: unchanged (3.4 MB read either way), so no new bus cost.
- The off path: a switch-gated capture with `Own` untouched is byte-identical by construction.

## What I did NOT check

- No build, no cargo, no test, no game run. Every number is from the logs on disk or the code.
- The title's ring write pattern: whether the 3.4 MB a frame rotates (a roughly 8 frame
  interval a slot) or hits a hot region (one frame). No counter separates them, and it decides
  S2's margin. This is the measurement to run.
- The copy engine's submit-to-fence latency on this PC under the relay's burst; not measured.
- The cost of an in-game epoch check (a 3.4 MB checksum, a GPU hash of the scratch and its
  readback): estimated from the copy rate, not measured. The hash pass exists (84 passes over
  139 pieces) but its ms is not printed anywhere.
- The in-game canary's own interference with the frame it measures.
- `GPU_RO_LEAVES`'s effect at runtime: uncommitted, unrun, and its review is not mine.
- Exa (not connected). The kit was read through graphify-kit and is silent on the epoch and
  the heap API; no kit text is copied.

## If the user keeps the route alive: the count (and only the count)

One diag switch, off by default, no capture in any product path until it answers:

1. At record, per captured span, a CPU checksum (0.11 to 0.17 ms for the ring).
2. Submit the capture on the copy queue; stamp submit, signal, and fence completion.
3. At the capture fence, a second checksum; count spans where the title wrote first, and
   histogram the latency.
4. Per frame print: capture latency (us), spans checked, spans where the write came first, and
   the ring's bytes. A run on the road spot and the shop.
5. Must-fail: a test that defers the capture past a rewrite must show `write first = 1`
   (CARD-CANARY-1 case A shape); a prompt capture with no rewrite must show 0 (positive
   control). A run with `capture executed = 0` is VOID.

The decision rule before any build: S2 is worth a design review again only if the write-first
rate is near 0 at the p99 of latency AND the measured saving is above the noise floor. On
today's numbers the second condition fails, so the honest expectation is that the count closes
the route by cost, not by contract.