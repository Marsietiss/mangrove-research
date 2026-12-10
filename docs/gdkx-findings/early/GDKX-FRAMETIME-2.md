# GDKX-FRAMETIME-2: lane / overlap / GPU angles vs the console contract (kit 10.0.26100.9661), 2026-11-29
Read-only. Code S = build-0.2.0-dev.21\crates\victory-gpu\src (H = S\host.rs). Docs: [kit-dir] (local) + 8 members fetched per file from the
archive.org docs-only ZIP (md-urls.txt lines 358, 1029, 1057, 1058, 1137, 1142, 1427, 1436, 1588; scratch copies only, outside every repo). Headers: [kit-dir]
Log facts: L = bvh-runs\20261129-134721-exp-uma1-series-s-play\victory.log lines 15905-16150 (heavy spot, card_bar 0, 46.3-47.3 ms @5.9-6.0k, the brief's split shape).
Trace facts: T = bvh-runs\20261129-092751-...\timeline.100.json (python -I). Tags: MEASURED / CODE / DOC / INFERRED.

## Bottom line
- The lane angle has no big "distrust" item left: what the lane re-does per submission (asking, heaps' round, no-op refresh tells) is 2-4 ms, and the one
  guarantee that would remove it (title writes a submission's inputs before its submit call) already failed once in practice (HEAP_TICKET, CC3), on evidence
  that is now confounded. The levers that reach the frame are: fewer host submissions (a tester-verified recipe we never ran), a shorter landing->lane hand-off,
  and the card side of C/E (12.4 ms of lane standing = card-bound, so card ms there reach the frame 1:1), where we emit ~700 full-pipe waits a frame.
- Survivors 1-3 together: -1.3..-4.5 ms, all same-output or tester-verified. 4-5 are gated by a census.

## Ranked survivors (score ~ gain x confidence / effort)
| # | idea | angle | gain ms/frame (path) | conf | effort | same-output | first test |
|---|---|---|---|---|---|---|---|
| 1 | `VICTORY_MERGE_SUBMISSIONS=1` (Peppa #20, ported, off, never A/B'd here) | 2 | -1..-2.5 | med-high (5080-verified -2) | 0 (env) | yes (argued in code + DOC: no ECL-boundary flush on Xbox) | one pair, counters below |
| 2 | Lane woken when title memory is complete; relay spins on the fence while a cap waiter stands | 2 | -0.3..-1.0 | high | small (1 fn reorder + spin) | yes | sub-spans in "telling", 1 pair |
| 3 | Re-test `VICTORY_HEAP_TICKET=1` on the COPY_DEST_KEEP baseline | 1 | -0.5..-0.9 | med | 0 (env) | yes by contract; CC3 picture doubt | same run as #1, shirt/face frames |
| 4 | Title barrier groups / pipeline syncs: full UAV wait only where the console drains | 3 | 0..-3 (unknown) | low until measured | medium | yes for the classes kept narrow | census + BARRIER_TEST=groups bound |
| 5 | Sealed-frame asking: one write-watch asking covers every submission already put in the line | 1 | -0.8..-1.5 | low-med | medium | by contract (class 1) | gated by #3 + a census counter |

### 1. MERGE_SUBMISSIONS (angle 2: fewer, larger host submissions)
- DOC: [kit-ref:9e5961b5], "[REDACTED: kit quote]" item 1: on Xbox the ExecuteCommandLists boundary flush is NOT issued (no barrier-free access across
  ECL calls); [kit-ref:3f277511]: ordering/visibility come only from fences, partial flushes and cache ops. So a correct title cannot rely on an ECL
  boundary for anything: joining title submissions into one host submission removes no synchronization the title used. [kit-ref:88035654], [kit-ref:9abd9f6e]:
  the token/flags only tag the frame / kickoff.
- CODE: S\queue\behind.rs:360-363 (gather across queues), :848-887 (merge_on, env + VICTORY_AB in diagnostics builds; window 200 us :890-894), log line :1137.
  The argument is written there: everything taken was given already and stands at nothing unmet; signals are set after the whole host submission ran (later, never earlier).
- MEASURED (L): 37 title submissions -> 17 host submissions/frame with JOIN_PARTS=8 (20 joined), "MERGE_SUBMISSIONS ... now false". Per host submission the lane
  pays fixed costs: asking 3.4/17, card_before 4.9/17, sending 1.5/17, heaps' round + end wait (1.8+0.6)/17, planning 0.6/17, bookkeeping ~2.2/18 (CRITPATH) = ~0.9 ms.
  SCOUT-INTEL.md:771: Peppa A/B on RTX 5080 = -2 ms with THIN=1 + JOIN_PARTS=8 (= our launcher). WORKBOARD has no in-game A/B of it here (ported in merge5, 11-2x).
- Gain: 17 -> ~10-12 host submissions x ~0.9 ms x ~0.6 on-path share = -1.5..-3; take -1..-2.5.
- Risk: low-med. Merged flights land later as a whole: the cap wait still ends at the long flight's landing (lists count unchanged), so expected neutral there.
  Gathering may wait up to 200 us for an untranslated part (translation has 10-20 ms slack, CRITPATH sec.4: rarely).
- Skeptic: "the cost is the first submission's refresh, not the count" - true for A+B's 13.5 ms, but D (4.6 ms on path: 3 submissions + big2's prepare) and
  the four small ones in A+B (5.2) are count-bound. Survives; it is also CLAUDE.md rule 3 (tester recipe not yet run).
- Test (one pair, env-only): Play-dev.21-best with/without `VICTORY_MERGE_SUBMISSIONS=1` (or VICTORY_AB=20,VICTORY_MERGE_SUBMISSIONS in a diagnostics exe = one session).
  Read: behind.rs:1137 "host submissions per frame: X for 37" (want <= 12), "gatherings ended at", "waited ms for parts not translated" (want ~0), "that thread worked
  X ms", "waited for flights ... lists in the air" ms, frame ms at matched draws (set_camera lock + re-teleport). STOP after 3 lines per phase.

### 2. Landing -> lane hand-off (angle 2; contract: L8 only orders title-visible effects)
- MEASURED: at the cap waits the lane is woken 0.95-1.73 ms (C) and 0.54-0.68 ms (E) after the card finished (CRITPATH sec.1). T: "landing: read-backs, telling the
  title" spans mean 153 us, top 0.8-1.0 ms (the big flights); "landing: copies in the card's memory" (fetch round trip) mean 724 us, top 2.4-3.0 ms.
- CODE: H:8534 relay_land; merge H:8577, copy_back_done H:8582-8586; then the telling loop H:8594-8627 (read_backs, card_done, own.landed, release_tables/scratch,
  Late::Write, Late::Signal), FINISHED/bury H:8628-8631, log_messages H:8633, and only then the line recompute + `LINE_LANDED.notify_all()` H:8636-8694. The cap
  waiter is relay_wait(WHY_MOST) H:6028-6047 via send_late H:8966. The relay sleeps on SetEventOnCompletion + WaitForSingleObject(INFINITE) H:6146-6150 (also for its fetch fence).
- Change: (a) early block = merge, copy_back_done, read_backs, Late::Write, card_done, release_tables/scratch, own.landed, line recompute (lists/written/by_copy/narrow)
  + notify; late block = Late::Signal (fence objects), FINISHED/bury, log_messages. (b) While a WHY_MOST waiter stands (the lane's core is idle anyway), the relay
  polls GetCompletedValue every ~20 us instead of the event, for both the flight fence and its fetch fence.
- Same-output: no byte the lane reads changes order: title memory (merge, read-backs, bottom-of-pipe values) is complete before the wake, as today; what moves later
  is only title-visible fence signals (the title is in Present, MEASURED 28-31 ms/frame) and our log. A lane that sees an older FINISHED or an unset fence is conservative.
- Gain: telling tail + log at the C/E landings (~0.2-0.6) + event wake latency x 2-3 fences per frame (~0.1-0.4) = -0.3..-1.0. Below ABAB noise: counters decide.
- Skeptic: read_backs and Late::Write may be most of "telling" (then (a) gains little) -> first test splits the span. Survives as small, definite.
- Test: diag sub-spans inside "landing: read-backs, telling the title" (read_backs / card_done / release / Write / Signal / log) from one existing-style timeline
  capture; then the new metric "card done -> lane woken" at the two WHY_MOST waits (want -0.3 or more each) and "lists in the air" ms.

### 3. HEAP_TICKET re-test (angle 1: CPU-written descriptor heaps)
- DOC: [kit-ref:f1533fe9] "Descriptor heaps" (copies from any heap via a cached read-only view; the title writes records itself); MINE-6 sec.3
  (descriptor heaps are WC, CPU-written); the class-1 rule (records read by submitted lists are the GPU's until a fence: S\queue\behind.rs:27-30).
- CODE: S\descriptor.rs:317-330 (a round begun after the submission's put-time covers it), :365 heap_ticket, :426-453 the lane's end wait, :543 take_now fix (8cd55079).
- MEASURED (L): lane "1.4-1.8 the heaps' records and what is swept" ahead + "0.6-0.9 waiting for the heaps' records" at the end; CRITPATH: 0.9 ms of heap waits on the path.
  CC2 (WORKBOARD 19:19, old base): heaps' wait 1.85 -> 0.1 ms.
- Why re-test (the earlier verdict is confounded): CC3 (19:41) judged one subtitle frame of the Hawaiian shirt vs NX1. That shirt's rainbow blocks were a separate,
  intermittent bug fixed only on 11-29 16:20 by COPY_DEST_KEEP (4/4 clean). Faces were already clean after take_now. So the CC3 shirt does not prove a ticket bug.
- Gain -0.5..-0.9 (path). Risk: medium; a real late-write path (streamed descriptors written after the submit call, benign on console) would show as wrong textures.
- Test: stack into run #1 (separate counters, one picture gate): `VICTORY_HEAP_TICKET=1` (+ COPY_DEST_KEEP=1 as in dev.21-best). descriptor.rs:747 line ("X found
  it over, Y waited for one"), lane "waiting for the heaps' records" -> ~0; capture_frames at the shirt and face spots vs the dev.21-keep run. Any texture change = off.

### 4. Barrier groups and pipeline syncs (angle 3: the card part of C/E)
- DOC: [kit-ref:3f277511] (execution waits only via fences, partial flushes, ACQUIRE_MEM/IDLE; L0/L1/K$ invalidates order nothing);
  [kit-ref:3bb613db] (completion flags CS/VS/PS_PARTIAL_FLUSH 0x100000/0x200000/0x400000, IDLE 0x80000000, SYNC_CPDMA 0x20000 vs pure cache ops);
  [kit-ref:9e5961b5] (AccessBefore/After -> cache WB/INV; Sync -> drains; buffer barrier Offset must be 0, so no ranges).
- CODE: S\list.rs:2534-2553 barrier_groups ignores the groups' contents and records a null UAV barrier for EVERY non-empty call; :1893-1921 sync() does the same
  for every SyncTop/BottomOfPipeX; the legacy path :853-910 already narrows (UAV only if a buffer is named). UAV_BARRIER :844.
- MEASURED: bvh-runs\20261127-010922-cfauto-TAY1\victory.log (copystat): 657-901 "waits for every earlier shader write" a frame for groups+syncs, 9 for legacy
  buffer barriers, 132-197 bounded indirect commands. Shapes logged (latest 3 logs): 0x100000, 0x700000 (partial flushes), 0xc380/0xc280 + control 0x20000,
  0xc3c0 + control 0x80020000 (cache WB/INV, CPDMA, IDLE); all address 0 (whole caches).
- Why it can reach the frame: C/E (20 ms) are card-bound with the lane standing 12.4 ms; card ms inside big1/big2/big3 come off the frame 1:1 until the stand is gone.
- Change (only after the census): keep the UAV barrier for any group with a buffer or global barrier, or a texture barrier whose AccessBefore has UAV/copy-dest/COMMON;
  drop it for texture-only groups with read/RT/DSV AccessBefore (our own per-resource transitions remain) and for syncs with no completion flag, no IDLE, no CPDMA.
- Same-output: the console itself does not wait in the dropped classes, and host-side hazards for RT/DSV textures are covered by our transitions. NOT proven for
  syncs that carry only cache flags but follow a partial flush in another call (keep them if any doubt).
- Gain: unknown; null UAV barriers are full drains on NVIDIA, ~700/frame. The classes that can be dropped may be small (texture RT->SRV already drains in its
  transition; BOP+TOP pairs are back-to-back). Bound it first.
- Skeptic: likely the survivors' weakest gain; kept only because it is the one lever on the card path and both tests are cheap and zero-risk.
- Test: (a) census counters in barrier_groups/sync (diag): groups by class (buffer / global / texture write-before / texture read-only), syncs by flag class;
  (b) upper bound: diagnostics exe with `VICTORY_BARRIER_TEST=groups` (copystat.rs:267-281, timing only, picture may break, ~60 s): "the card's clock: about X% busy"
  and "waited for flights ... lists in the air" ms vs off. Go only if (b) shows >= 1.5 ms less standing AND (a) puts >= 30% of the waits in the droppable classes.
  Fold FRAMETIME-1's M1 card stamps into the same diag run.

### 5. Sealed-frame asking (angle 1: frame-scoped inputs)
- DOC: [kit-ref:280507b5] / [kit-ref:d9db9f60] (the CPU runs at most Period-1 frames ahead; period 3 measured, exp/frame-origin);
  [kit-ref:9abd9f6e] (each submission names its frame); class-1 rule (behind.rs:27-30).
- MEASURED: the title is a whole frame ahead ("the present was in the line 100%", FRAMEPREP-RUN.md:52): when frame N's first submission asks, every submission of
  N is already submitted, so every title write any of them reads has happened. L: lane asking 3.4 ms (first submission ~1.0, CRITPATH), 0.8-0.9 ms "telling those
  known to copy nothing"; 588 kernel askings over ~2 GB/frame, 1.2 GB asked by submissions.
- CODE: H:9679-9706 ask_once per submission over asked_spans(runs); S\watch.rs:723-743 once()/ask_once (its doc already makes this argument within one submission);
  reuse descriptor.rs:317-330's put-time stamps (behind.rs preparing_put_at).
- Change: an asking begun after submission k was put covers k for title writes; k re-asks only ranges our own CPU steps, read-backs or landings wrote (we know them).
- Gain: later submissions' asking on the path (~1.2) + part of the no-op tells (~0.5): -0.8..-1.5. Effort medium.
- Skeptic: it is HEAP_TICKET's argument applied to all title memory; if #3 shows wrong textures, this dies with it. ASK_EARLY already asks beside (3.0 ms on its
  own thread), so part of the lane's 3.4 may be beside already. Survives only gated.
- Gate (counter, no behaviour change): "pages a later asking finds title-written inside spans of submissions put before the frame's first asking, excluding our
  own writes" per frame. Build only if #3 is clean and this reads 0 over 3 minutes.

## Batch (one build, two short runs)
- Run A (no build, play exe): dev.21-best + `VICTORY_MERGE_SUBMISSIONS=1` + `VICTORY_HEAP_TICKET=1`, heavy spot, camera lock, 3 lines; shirt + face spots
  capture_frames. Baseline reused (dev.21-keep 47.35 @7040). Attribution by their own counters; bisect only on a picture change or a loss.
- Build (cargo only under BUILD-HOLD): #2 (reorder + spin, with the telling sub-spans) + #4(a) census + #5 gate counter + FRAMETIME-1 M1 stamps.
- Run B (diag exe): 1 pair `VICTORY_BARRIER_TEST=groups` off/on (timing only) + census lines; #2 judged by its hand-off counter.

## Refuted / not new (one line each)
- Copy back only what the title writes back from L2: every logged sync is address 0 without GL2_RANGE (full WB/INV); no range data to use.
- Written ranges from enhanced buffer barriers: [kit-ref:9e5961b5] says buffer barrier Offset must be 0 (whole buffer); no information.
- AllocateFromCommandAllocatorX frame-scoped memory: only the BVH builder uses it (S\list.rs:1949-1972), RT off: 0 ms.
- Earlier fence signals / Signal2X params: the title is not the pacer (28-31 ms in Present, fence waits 0.1-0.3 ms): 0 ms.
- ExecuteCommandLists2X token for frame boundaries: the lane already knows them (present in the line 100%): 0 ms.
- Pipelined translation: list threads finish T+28..37 for lists needed at T+47: 10-20 ms of slack, 0 ms.
- Reorder a younger big flight ahead of older other-queue ones: no queue census, breaks I1/I2 numbering, and #1 takes the cheap part.
- Cap wait ends at card-done instead of landed: D's refreshes would race big1's landing through aliasing copies (stretch class): not same-output.
- Fetch compacted on the card inside the flight (no relay round trip): <= ~0.4-0.6 ms on the path at C, large effort.
- Double barriers of BOP+TOP pairs, and our 17 check-list UAV barriers: back-to-back drains with no work between cost ~0.
- Hot guarded blocks left open: every later refresh would have to compare them (~32 MB x 17 submissions) unless #5 holds; alone it costs more.
- attr_skip=1 (GPU-read-only memtypes 2/4/0xB): no evidence of fetch MB there; allocclass is on only in diagnostics builds; low.
- Heap sync off the lane: already aside (S\descriptor.rs:205-218); only the end wait is on the lane (#3).
- Per-list multi-threaded prepare / prepare pipelined one submission ahead: = REWRITE-PLAN stage 2 (singletons PREPARED/ask/CARD_WORK); not new, very high effort.

## Side note: one closed verdict that is confounded (not re-proposed, only flagged)
- guard_lock_split (WORKBOARD 14:25): draws rose 7044 -> 7310 -> 7469 -> 7642 over the four phases. With the same-day slope 3.86 ms per 1k draws (run 134721 fit),
  the pairs read -0.2 and -2.5 ms draw-corrected (mean -1.4), i.e. inconclusive rather than negative. If a slot opens, one pair with set_camera lock settles it.
