# MAX-STRETCH-ATTRIB-1: what the frame-start gate orders besides "landing over a newer title write" (2026-11-30)

Read only. No edits, no cargo, no game. Code: `W\build-max-titlewins` (exp/max-titlewins 0153d5750 + the uncommitted v2
`title_wins_arm` tree). S = `build-max-titlewins\crates\victory-gpu\src`. Kit: GDKX 10.0.26100.9661 (`[kit-dir:52e6d8ab]`),
used through our own findings in `W\build-gdkx-findings\docs\gdkx-findings\` (IDs FP-, SY-, MEM- below). Nothing copied from the kit.
Logs: `freezerun-20261129-213123\Mangrove-0.3.0-dev.1\bvh-runs\` 115655 (9b: 0 / flip / gate phases), 122926 (9c probe),
130838 (9e), 133201 (9h), 054254/054732 (batch7 flight).

## 1. Kit answer (question 1)

**What the title may write when it starts frame N+1 while frame N's GPU work still runs.**
- Its origin wait can hand out N+1 while N-1 and N are still on the GPU. The title asks for period 3 and polls the origin
  with time-out 0 and token-on-time-out (FP-1, FP-3). So a CPU that is up to two frames ahead is normal console behaviour.
- It may write anything that frame N's GPU work does not read or write:
  - its next per-frame slot, in rings it indexes by frame number;
  - its new constants;
  - new descriptor records in slots that N does not use.
- Its safety comes from **its own bookkeeping, never from the platform**:
  - fences or bottom-of-pipe values it waits for before reusing memory the GPU touched (SY-4, SY-9);
  - at least P per-frame slots when it reuses by frame index without fences (FP-7). This is legal because origin N implies
    frame N-P finished (FP-2).
- The console versions nothing:
  - a CPU store is seen by any GPU work that runs later (SY-9);
  - a store made after a submission is not owed to that submission (MEM-5);
  - descriptor records are read when the draw executes (SY-10);
  - a DMA read beside later work reads whatever memory holds then (SY-8).
- **What the title relies on: one memory and its own ordering.** Nothing on the console copies, refreshes, lands, or
  rounds a store up to a page (MEM-12).

**Our host-side mechanisms with no console counterpart.** Each one can go wrong only when frames overlap, because it
assumes a single "now" that overlapping frames do not share:

| Mechanism | What it assumes | Breaks under overlap when |
|---|---|---|
| Refresh into host copies (S\shadow.rs `update`→`update_around` :5803→`update_free` :5926; `resend_ahead` :5385) | the copy has one state that all lists in the air agree on | the store goes in place into a copy that frame N's in-air lists still read, with bytes that are not the newest |
| Title bytes put in under shader writes (`merge_under_writes` :5470-5690, page store `merge_page_under_writes` :5706-5760; caller S\host.rs `stale_under_flights` :4840-4880) | title memory minus the copy's reference = what the title wrote | a sibling copy's landing changed title memory, or a writer's bytes reached this copy on the card (`card_ahead`) and are not in title memory yet |
| Landing / copy-back (`relay_land` host.rs:9576; `card_merge_relay` shadow.rs:6619; `relay_merge` :5010) | the copy holds this flight's end state | later flights or sends changed the copy (fetch beside N+1: host.rs:3816-3832 `relay_copy`, host\torn.rs, host\flight.rs) |
| Relay fetch on the copy queue | (SY-8) it needs its own snapshot of the flight's end | without capture it reads the copy mid-N+1 |
| Texture read-back / staging (`Step::Texture` host.rs:13136, texback) | one staging buffer per texture | N+1's preparation rewrites the staging buffer before N's upload copy runs |
| Write-watch reset / journal (`watch::ask_once` watch.rs:735; `landed_beside` :2976; `landing` :2941) | one asking order for everyone | a landing and a preparation interleave (designed against: the note comes after the bytes) |
| Guard arming / rest (watch.rs `rest` :2068; `arm_for_title` :3734) | the block's bit reflects every write since the copy took it | gaps in the window between a take and the re-arm (covered by the rest rule) |
| Per-copy pending / snapshot / Flights (shadow.rs `writing` :4784, `copy_back_done` :5122) | a reference per copy, not per flight | `pending` never empties under continuous overlap, so the snapshot is never taken again and only patched |
| Descriptor slots (S\descriptor\host.rs: slot i is made from title slot i; raw twins 1:1, :270/:3607) | slots follow title writes | only when we remake a slot for our own reasons (remaps, placed views) |
| Page remaps applied at once (watch.rs `title_memory_remapped` :5539, `views_mapped` :5080) | (kit) remap is queue work | a remap goes in while N reads the old pages |

## 2. What the judged results say (the facts, ordered)

| Config | Title may run ahead of landings | **Our preparation of N+1 overlaps N in the air** | Verdict |
|---|---|---|---|
| throttle 0, pass_frame 1, flip | yes | yes | stretch |
| drain 2 (the title's present held until F-1 landed) | 1 frame | **yes** | stretch (MAX-MORNING, WORKBOARD 04:40) |
| title_wins / landing_yield / + arm | yes | yes | stretch |
| flight capture, full 256 MB arena, 0 overflow | yes | yes | stretch (fetch "wrong version" 35.5 -> 1-4/frame, WORKBOARD 04:13-04:40) |
| **drain 1** (the line of `queue::behind` stops at the present until it has landed; the title still records N+1) | **yes** | **no** | **clean** |
| **gate** (origin T waits for the present of T-1 to land) | no | no | **clean** |
| cap 32 | yes | rarely (N mostly landed before N+1 is prepared) | clean |

- **Drain 1 alone decides it.** The title writes N+1 into title memory while N is in the air, and the result is clean.
  So no title-side ordering is needed:
  - not the landing over a newer title write (title_wins);
  - not the title's frame depth.
- What matters is that **our preparation of N+1 runs while frame N's flights are not landed**. S\host\drain.rs:28-38 says
  exactly this: "if only 1 is clean, it is ours". The testers of #2185 said the same.
- Flight capture with a full arena still stretched. So the copy-queue fetch reading the copy mid-N+1 is not the whole cause
  either.
- So the cause is in **what preparing N+1 does** (S\host.rs `run_deferred` :13003 and the steps before it) while N is
  unlanded:
  - in-place stores;
  - merges;
  - asks;
  - marks;
  - the landing's view of all these.

**Counters from run 115655, by phase** (one session, stretch spot; my per-phase averages of the frame lines):

| Phase | Fetch "not what its flight ended with" /frame | Of them found whole again | Title bytes put in under flights (pages, MB) | Refreshes under other copies' writes |
|---|---|---|---|---|
| 0, cap 64 (stretch) | 38.2 | 29.4 | 245, **2.43 MB** | 17.9 |
| flip (stretch) | 32.9 | 26.3 | 298, **3.76 MB** | 18.8 |
| 0 again (stretch) | 37.4 | 28.8 | 286, **3.48 MB** | 17.9 |
| gate 64 (clean) | 6.2 | 5.9 | 118, **0.63 MB** | 10.5 |
| gate 256 (clean) | 5.1 | 5.1 | 107, **0.61 MB** | 9.4 |

- At the 9h stretch phases (cap 256) the merge put in 2.18-2.30 MB/frame. The refreshes under other copies came to 25/frame,
  of which 18.5 were served on the card.
- The pairs seen most were two 4 MiB windows, each refreshed under small writer copies:
  - #125 at 0x98bc00000 under #181, #3241, #3245 and #3246. Three of these are 0x1910 bytes each and sit side by side at
    0x98be71460 / 0x98be72d70 / 0x98be74680: per-object GPU-written buffers.
  - #3424 at 0x50ec00000 under #27.
- **The merge is the one store into copies that grows 4-6x exactly when the gate is off.**

## 3. Ranked candidates (fit to every fact)

### #1 (best fit): N+1's merge of "title bytes" under N's declared writes overwrites writer bytes that only the card has

**Where.**
- S\host.rs:4840-4880: `stale_under_flights`, with `late_exact` (stage 2/3, on by default with the relay).
- S\shadow.rs `merge_under_writes` :5470-5690 and `merge_page_under_writes` :5706-5760:
  - in-place store into the PC-memory mapping at :5750, and into the reference;
  - for a card copy, the changed runs are pushed to `dirty` and sent up.

**The asymmetry (verified in code).**
- The refresh leaves alone the bytes that `refresh_from_writers` gave the copy on the card. `update_around` :5815 adds
  `held_in()` (`AHEAD` marks, held while an older writer is unlanded, `from_writers_held` host.rs:5400) to `busy`.
- The merge's `busy` is **`pending` only** (:5490-5500). It never looks at `held_in` / `AHEAD`.
- So, for any page in a declared range that the journal calls written since the copy took it, the merge writes **title
  memory as it is now** wherever it differs from the copy's reference.

**Why title memory differs from the reference without any title store.**
- A sibling copy's landing (the writer copy #3245 landing frame N-1, `landed_beside` "copies of the memory there have not
  what was put in either") changes title memory. This copy's reference has not seen that change.
- So the merge takes the writer's **older, landed** bytes for title writes. It puts them over the **newer** bytes that:
  - the card copied in for frame N (card refs, `card_ahead`);
  - or N's shaders wrote through this copy.
- For a PC-memory copy or window, it does so in place at once, while frame N's draws that read them are still in the line.
- It then notes the page as taken at `now` (:5656-5664), so no later refresh corrects it until the next write.

**Fit.**
- **Gate / drain 1 clean.** At N+1's preparation everything of N has landed, title memory holds N's bytes, and the merge
  moves only up to date bytes.
- **Drain 2 / flip / throttle 0 stretch.** N's writers are unlanded, so title memory is a frame old.
- **The signature: "one-frame stretched polygons".** Some vertices or bones are one frame old.
- **Close, animated NPCs/cars only.** The 0x1910 per-object writer buffers inside window #125 change every frame. Static
  data is the same in both frames.
- **title_wins / landing_yield / arm cannot help.** No title store is involved: the "title bytes" are our own landing's.
- **Flight capture cannot help.** It fixes what the fetch reads, not the merge.
- **refresh_from_writers 0/1/2 cannot help.** It serves the writer's bytes, and the merge reverts them.
- **CARD_ALL+WINDOWS_OWN / PICKED_WRITES worse.** There are more copies with declared ranges and more sibling landings, so
  more merges. For card copies the reverted runs are sent up behind the card-ref copy.
- **Cap 32 clean.** Writers land before the next frame is prepared.
- **The probe's 83 + 132 hits on 0x47ff0000 / 0x47780000 / 0x477a0000 / 0x47fc0000.** These are blocks where a
  previous-frame flight writes, or which it reads, while the next preparation merges and refreshes them.

**Not shown yet.**
- That window #125 / #3424 (or the 174 MB heap copy) carries a `pending` range over those writer bytes while the merge runs.
- That the merged runs actually meet `AHEAD` bytes. Counter A below answers both.

### #2: N+1's in-place refresh reverts card-made bytes of a copy that are neither declared on it nor marked

**Where.** `update_free` / `copy_stale` (S\shadow.rs:5926) and `resend_ahead` (:5385). They write title memory into the
PC-memory mapping (windows, shared buffers `host.rs:3385` x5000) at once, at preparation.

**What they protect.**
- `pending`: this copy's declared shader writes;
- `held_in`: `AHEAD` marks, while an older writer is unlanded.

**What they do not protect: bytes the card put into the copy for frame N by other routes.**
- fills done on the card instead of waiting: 113-116 a frame, from a writer's host copy (`card_steps`);
- title buffer copies done at their place in the lists: 24 a frame, "out of what shaders wrote";
- picked-view writes that are not declared (PICKED_WRITES off);
- marks let go when the fence passed but the writer has not landed yet: "marks let go by that look", 1.4-1.8 a frame.

**What goes wrong.** Title memory is older there until N lands. A refresh for N+1 stores the older bytes in place under
N's in-air draws, and for N+1.

**Fit.**
- It fits the same facts as #1: gate / drain 1 clean, drain 2 and the rest stretch, capture, title_wins and
  refresh_from_writers irrelevant, cap.
- It is weaker than #1 in two ways:
  - the code has explicit guards for most of these routes;
  - the window refreshes under writers are already served or waited for (0.56 waits/frame).
- So it stays as the "other holes" class that the same counter design catches.

### Lower (with the reason)

3. **(d) The relay fetch / shared reference across overlapping flights.**
   - `card_merge_relay` takes every byte that differs from the CPU side as N's, and a later flight's bytes may be fetched
     (host.rs:3828-3831).
   - Fetch mismatches are clearly overlap-bound: 33-38 a frame vs 5-6 under the gate.
   - But **full flight capture still stretched**, so at most a contributor. In 9e/9h stretch phases, unresolved suspects
     were only 0.03-0.25 a frame.
4. **(a, part 1) Our late preparation reads N+1 title bytes into N's copy.** Drain 1 allows this (N is prepared after the
   title has begun N+1) and is clean. Unlikely.
5. **(e) Descriptor slots rewritten in place.**
   - Host slots are made 1:1 from the title's slots, at the title's write or at the draw that reads them
     (descriptor\host.rs:1-6). That is title or translation time, which drain 1 does not order.
   - Clean under drain 1, so ruled out as the main cause.
   - Our own remakes (placed views 44k, "made stale by a newer view of other memory" 101k since the start) remain a
     texture-side risk, not geometry.
6. **(b) Write-watch reset / notes dropped by N+1's refresh.**
   - `landed_beside` notes after the bytes are in, with a fresh asking number (watch.rs:2960-2967).
   - `stale_runs` never notes pages it holds only in part.
   - The race is designed against. An overlap-only hole is not found.
7. **(c) Guard / arm.**
   - Arm made blocks fault again (16-34 a frame), with 0 kept bytes and still stretching. Arming notes "not clean", so it
     never hides a write.
   - Not it.
8. **(f) Page remaps applied at once.** The remap counters are tiny at the spot: texture refreshes deferred over a remap
   0.1-1.5 a frame. Nothing ties them to animated objects.

## 4. Cheap counters (no 20-50 ms probe; bounded)

**Counter A (for #1): "merged over writer bytes"** (in `merge_page_under_writes`, S\shadow.rs:5706).
- Only where the copy's `ahead` flag is set (one relaxed load; a few copies a frame) and the runs are non-empty:
  - Take the copy's `AHEAD` marks once per merged page.
  - Intersect them with the runs.
  - Classify each meeting by `from_writers_held`: older writer still unlanded (by=1) or not.
- Sampled 1 in 8 merges, at most 64 KiB a frame: compare the copy's old bytes with the title bytes going in.
- Also count the same for copies with **`pending` that overlaps another copy's declared ranges in the line** (`by_copy`,
  host.rs:4900). This covers sibling landings without marks. Use only `touches()` on the joined `written` list, which the
  line already keeps.
- Line (under `victory_gpu::host`):
  `merged over writer bytes per frame: runs X (bytes B), over AHEAD marks M (writer unlanded U), over another copy's
  declared writes W; sampled changed bytes C; top pairs (copy, writer)`.
- Cost: a lock of `AHEAD` only for flagged copies, and memcmp of at most 64 KiB a frame. Expect well under 0.1 ms.
- **Reading.**
  - Stretch phase: U and C above 0, top pair #125/#3424 under the 0x1910 writers.
  - Gate phase: U about 0.
  - If U stays 0 while it stretches, #1 is refuted.

**Counter B (for #2): "in-place stores under unlanded card bytes".**
- Per Shadow, one `AtomicU64 card_made`: the highest flight number that put bytes into the copy on the card, set where
  those are planned:
  - fills on the card (`card_steps`);
  - card refs;
  - placed copies;
  - picked writes.
- In `update_free` / `resend_ahead` for PC-memory copies, when `card_made > landed` (`LANDING_FLOOR`, one load):
  - count runs and bytes;
  - sample 1 in 16 runs, at most 4 KiB each and 256 KiB a frame, comparing old bytes with new;
  - also split by whether the reader flight that last refreshed the copy (`read_mark`, one `fetch_max` per `Step::Refresh`)
    is still in the air and of an older frame (`passframe::entry_frame`).
- Line: `in-place stores into copies with unlanded card bytes per frame: runs, bytes, sampled changed bytes, of them under
  an older frame's reader in the air; top copies`.
- **Reading.** The same in 0 / flip vs gate phases. Changed bytes above 0 only without the gate names the copy.

Both counters are off-path loads unless a flagged copy is met. They need no game change beyond a lean build. One session
with 0 then gate at cap 256 is enough: about 3 min, STOP-RUN once both phases have 30 s of lines.

## 5. Fix sketches that keep the cross-frame overlap

**For #1 (small).**
- Make `merge_under_writes` leave alone what `update_around` leaves alone:
  - take `busy = pending minus held_in()` per page;
  - skip runs that meet bytes declared by another copy's flight still in the line (the `by_copy` / `under_others` test the
    refresh path already has).
- Those bytes are the writer's until it lands. At its landing title memory gets them and the mark is let go. The next
  refresh then takes them whole (the existing `card_ahead` rule).
- A title byte that really changed there is a race on the console too (SY-9). It waits one landing at most.
- For card copies, also skip pushing those runs to `dirty`.
- Do not note the page as taken (:5656-5664) when any run was skipped.
- Cost: one `held_in` look per merged page of a flagged copy. No wait anywhere.

**For #2.**
- An in-place store into a PC-memory copy range whose `card_made` is unlanded is not done on the CPU.
- It goes as a queue-ordered copy: an upload slot plus CopyBufferRegion in N+1's own list ahead of its lists. This is the
  existing send-own / `card_ahead` route, applied to these ranges only, not CARD_ALL wholesale.
- The range stays marked until the card-made writer lands. Then the next refresh takes it from title memory.
- Frame N's draws keep their bytes, N+1 gets the newest on the card, and nothing waits.
- Fallback, if the counter shows few hits: a bounded wait for that one writer's landing (as `refresh_waits_writers`, but
  keyed by `card_made`). Still no frame-wide gate.

**Judge** (after the counters agree):
- one exe with fix #1 behind a live switch, at the stretch spot, cap 256;
- A = switch 0 (control, stretch), B = 1 (expect clean, counter U about 0 and ms as A), then gate as the clean reference;
- STOP-RUN when B has a verdict.

## Refute (independent)

**Verdict: REORDER.** Read only: code `build-max-titlewins` (0153d5750 + uncommitted v2), logs 9h 133201 and 9b 115655,
WORKBOARD, STRETCH-CAP-2. Kit question 1 answer above is accepted as written. No edits to code, no cargo, no game.

**#1 as written cannot fire.**
- AHEAD marks come from one place only: `record_from_writers` calls `card_ahead` (host.rs:10767).
- A plan is refused for any copy whose shaders were ever declared to write it:
  - `refreshed_refused(picked, shadow.written())` at host.rs:10591, defined at :5558-5566;
  - `written` is set at shadow.rs:4693 and never cleared (doc at :6345: "ever declared").
- `merge_under_writes` returns at once without `pending` (shadow.rs:5483). `pending` comes from `writing`, which is
  called for `Step::GpuWrite` (host.rs:13174, after `gpu_writes` set `written`). The other caller is picked writes
  (host.rs:11111), and with picked on every plan is refused.
- So the merge never meets an AHEAD byte, except for marks laid before a copy's first ever declared write. Counter A's U is
  0 by construction: running it cannot confirm #1. The `held_in()` half of fix #1 is a no-op.
- **The cited evidence is from the refresh path, not the merge.**
  - The hot pairs (#125 / #3424 under the 0x1910 writers) are "refreshes under other copies' writes". `under_others`
    takes out the reader's own declared ranges (host.rs:4945-4959), so these bytes are never in that copy's `busy`.
  - #125 and #3424 are served on the card 17-23 times a frame, with **0.00 "shaders write the refreshed copy"** over the
    whole of both 9h (1395 lines) and 9b (306 lines).
  - So they are copies that were never written. They have no `pending` and are never merged.
- **The merge volume is a correlate.**
  - 9h: 223 pages, 31.7k runs, 2.1 MB a frame, about 70 bytes a run; 9b about 40 bytes a run.
  - That is the title's ring of constants in whole words (card_steps comment at host.rs:4867-4870; `words_under`).
  - It moves from refresh to merge whenever flights are in the air. It grows with the gate off for that reason alone.

**#2's in-place premise is refuted by a judged run.**
- CARD_ALL=1 + WINDOWS_OWN=1 (105053, WORKBOARD 10:53/10:54):
  - every copy has two sides (shadow.rs:760-770, 922-928);
  - SEND_OWN sends each submission's own bytes (send.rs:1-20), so lists in the air read exactly what they were
    prepared with;
  - result: stretch within seconds at 64, worse at 256.
- STRETCH-CAP-2 suspect 3 was written to fail exactly on that result.
- "Marks let go by that look" is not "let go before landing". `held_by` still asks for older writers after the fence
  (host.rs:5291-5299, 5400-5425).

**Also already judged.**
- The route of a reader that is not written, under another copy's writes, is out: 163349 ran `refresh_from_writers 0` +
  `refresh_waits_writers 1` and stretched at 64, also with `full_wait` and `placed_refresh_wait`.
- The fetch is out: flight capture still stretched.
- The landing over a newer title write is out: title_wins / landing_yield / arm.

**What every fact still allows (new order).**
1. **N+1 is given bytes that an older flight still in the air will change, through a route that no wait or hold covers.**
   - Our preparation, not the title, decides it (drain 1 clean, drain 2 stretch).
   - It is not when or where we store, since two sides made it worse.
   - What makes it worse is anything that lands later: small writers get two sides with CARD_ALL, and copies on the card
     get no `by==1` hold in mode 1 (shadow.rs:5337-5340).
   - The routes left:
     - (a) the merge into a **written** copy over bytes that **another** copy's flight declares. This is the half of #1
       that survives. The own-range cut in `under_others` hides these bytes from the waits and the card refs, and
       `card_refs` would refuse them (OwnWrites / RefreshedWritten).
     - (b) a placed copy's title-memory copy at submission out of a source that a flight in the air writes
       (place.rs header: "left to the landing").
     - (c) shader writes nothing declares: `gpu_writes` of copies in place returns before declaring (shadow.rs:4689-4691),
       and the card's writes are not seen by write watching.
   - The 5-10 s that cap 32 takes to clear (STRETCH-CAP-2:56) points to wrong bytes that are **kept**:
     - in title memory after a landing;
     - or in a copy noted as taken (merge :5673-5677);
     - rather than one late read per frame.
2. The rest as ranked by the analyst: the fetch as a contributor; descriptor remakes and remaps (counters D/F/G/H were
   never built). #2's "in place under N's draws" is dropped.

**Single next run (about 4 min; no verdict by eye).**
- Build one lean exe with two counters:
  - **L "given before landing".** At each landing (`put_changed` from copy_back, `relay_merge`, `card_merge_relay`),
    intersect the runs it puts into title memory with a per-frame ring of at most 4096 title ranges. The ring holds the
    ranges that refresh, merge, resend, placed copy or fill gave to any copy after this flight was submitted, recorded
    only where they touch the line's declared writes, the reader's own included. Sample the differing bytes 1 in 16,
    at most 64 KiB a frame. Line: runs, KB, by route, top (reader, landing copy, route).
  - **A' = counter A without U.** Merged runs over another copy's declared writes, writer unlanded or landed, top pairs.
- Run at the shop front with close NPCs, cap 256: throttle 0 for 60 s, then gate for 60 s, then 0 again; STOP-RUN.
- Reading:
  - L or A' above 0 only with the gate off names the route, and with it the fix (A' = the under_others part of fix #1).
  - Both 0 while it stretches retires the whole "N+1 given bytes before their landing" class. The next would be our
    CPU-side readers of GPU-made data and the D/F/G/H counters.
