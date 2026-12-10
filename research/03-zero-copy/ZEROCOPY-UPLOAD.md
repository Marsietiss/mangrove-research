# ZEROCOPY-UPLOAD: removing the copy up (design, 2026-11-30)

What was done: design only. No code edits, no build, no cargo, no game, no card test, no post, no push. No worktree was touched.

Sources and keys:
- Z/ = `W\build-zerocopy\crates\victory-gpu\src\`, branch `max/zerocopy-z1`, head bfed02242 (the count build). The worktree is clean. Every Z/ line cited below was read there.
- G/ = `W\build-zerocopy-gate` (card tests): the numbers come from W\ZEROCOPY-GATE.md and W\ZEROCOPY-GAP.md (including "PARTS AND MIX").
- The code graph (`W\docs\graph\src-current\graphify-out\graph.json`) was used first, for callers and callees of `send::take` (called by `card_take` and `card_record`), `Host::card_take` (called by `submit`), `card_dirty` (called by `card_gather`) and `run_deferred` (called by `submit`). Its line numbers run about 25-30 lines off Z/. As REFUTE 2 found, calls made through a `Shadow` method have no caller in the graph (`Shadow::update` lists only tests), so a text search over Z/ completed those.
- S-log = `W\rel045-dev2-check\Mangrove-0.4.5-dev.2-proof\bvh-runs\20261130-225710-mangrove-series-s-play\victory.log`. This is count run 2: exe from bfed02242, 256 lists, `VICTORY_INPLACE_LAND=count`, `UNIFIED_BACK=0`, lazy landing on. I used the 23 frame lines in play (20:58:12-21:00:05Z, more than 1,000 draws a frame) and the companion lines of each 5-second span.
- X-log = `...\20261130-231622-mangrove-series-x-play\victory.log`. This is the user's own launcher run: second console mode, ray tracing on, 32 lists, the dev.2 exe, no count lines. I used 74 frame lines in play (21:19:29-21:25:51Z).
- K/ = the kit, GDKX 10.0.26100.9661 (`[kit-docs-root]/`). I found pages through the kit graph (`[kit-dir:d744c3b3]`) and read the paragraphs I cite. Kit content here is in my own words; no kit text was copied.
- Exa: three searches (search words only), plus the full text of three pages. The results are untrusted and each is cited by URL.
- Labels: **KIT** (the kit says it; the page is named), **MEASURED** (a log, a test or code read by me; source named), **THEIRS** (another project or a tester; not checked by me), **DESIGN** (a proposal), **GUESS** (my estimate). A **named blank** {LIKE_THIS} is a number that is not measured yet; the step that fills it is named beside it.

---

## Verdict (first)

**Build the count step (U0) now. Build the pull itself (U1) only if U0 passes its gates.** The expected gain from U1 is modest: **about 1-3 ms a frame in the first console mode and 2-8 ms in the second.** Confidence is **low**, because the main input (the share of upload bytes that can be pulled in place) has never been measured.

Why the gain is smaller than the 9-23 ms "copies" headline:
1. MEASURED (code): the frame line's "copies" is not the sends. It is the refresh: the CPU copies title pages into our host copies, and the time includes the write-watch asking, plus fills, our own title copies and placed copies (Z/host.rs:13268-13450, 14326-14342). The sends are a second CPU copy, on a line of their own: "taking them out of the CPU sides", 1.4-2.2 ms (S) and 3.4-6.1 ms (X). For copies in the card's memory, the CPU therefore copies each byte twice.
2. MEASURED (another run, 20261130-142415, cap 256, W\MAX-PREPSPLIT-RUN.md): of the refresh's thread time, about 52 % is the write-watch asking, 38 % the memcpy and 10 % the bookkeeping. A card that reads title memory in place still needs to be told which pages changed, so the asking stays.
3. MEASURED (S-log, X-log): only 44-45 % of the "copies" bytes go to copies in the card's memory (sent up: S median 28 of 62 MB, X median 69 of 157 MB). The rest goes to host copies in PC memory (windows, small buffers) and to fills. Of the card's share, only the part on title memory that can be opened (section views today) and that no flight in the air writes can be pulled.
4. THEIRS (xcl #2844, fxceless #1387, FX #1083) and MEASURED (G/): binding the title's own pages in draws ("no copy at all") loses on NVIDIA. GPU loads from an imported heap are about 10x slower than from a driver heap in the same PC memory when few threads load; streaming loads from many threads still reach 45 GB/s. **So "in place" should mean a bulk card-side pull into the card copy, never a draw reading title memory.**

What the design does establish, apart from milliseconds:
- **DESIGN, the central finding.** The console contract places the GPU's read of CPU-written memory at the time the work runs, not at submission (section 2c). So a pull that reads title memory in place in the plan's prelude, at its turn on the card ("execution-time pull", option E), is legal. It needs no CPU snapshot, no copy queue and no versions. Only one ordering hazard remains: GPU commands of the title that **we** run early on the CPU, at prep (copies, fills into title memory, free placed copies, CopyMemoryToMemory). These are a few per frame, about 0.1-0.5 MB, and section 2d gives the rule for them. The authors of `send.rs` reached the same view of title CPU writes in its header (Z/host/send.rs:5-14).
- **DESIGN, a simplification of Z1.** For blocks Z1 leases to the card (revision 3, CARD state), the store pass lands every GPU write in title memory in queue order. So an execution-time read of title memory already holds every earlier pass's stores. R3-1's snapshot, its 16-bit `gen` per dword, the F ring and the deferral re-listing are then not needed. Forced runs stay, and one new rule is added: none of our early CPU writes may go into CARD blocks (section 4). This needs an independent refute before anyone builds on it.

Gates for building U1 (all from U0, section 5):
- G-U1: at least 40 % of card-copy upload bytes lie in copies that have never been written, on title memory with parts, not under writers.
- G-U2: title rewrites, between take and execution, of pages inside the plan's own read ranges are under 0.1 % of listed pages.
- G-U3: our overtaking writes are below 1 a second.
- G-U4: memcpy is at least 30 % of the copies' time on the submitting thread.

---

## 1. Where the copy-up time goes today

### 1a. The path (MEASURED, code, Z/)

For each submission, on the prep thread (with helper threads for the wide parts):

1. **The steps of the lists** (`HostList::run_deferred`, Z/host.rs:13268-13450), in list order:
   - `Step::Copy`, a title buffer copy that we perform on the CPU: `copy_mapped(dst, src)` writes title memory at prep, `watch::wrote` notes it in the journal, and `send_copied` marks the card side stale (13291-13316).
   - `Step::Fill`: title bytes copied into memory of the list's own (13317-13337).
   - `Step::Placed`: copied early into title memory only when no flight in the air touches its source or destination, the `free` case (13338-13364).
   - `Step::Refresh`: queued into the batch (13365-13376).
   - The time and bytes of the copies and fills go into `PREPARING[0..1]` (13449-13450).
2. **The refreshes** (`Batch::refresh_front` 14522-14637, `flush_all` 14775-14857, both spread over threads; `Batch::update` 14326-14342) call `Shadow::update` (Z/shadow.rs:6229):
   - `update_around` (6266-6300) leaves out the ranges that flights in the air write (`pending`, `held_in`).
   - `update_free` (6389-6419) asks the write watch or journal (`watch::writes`).
   - `copy_stale` (6481-6503) works out the written pages since the last take, and `take_all`/`take`/`take_now`/`copy_now` (6508-6750) copy them **whole** from title memory into the copy:
     - for a copy in PC memory, into the memory the card reads over PCIe;
     - for a copy in the card's memory, into its **CPU side** (`Card::staging`, a shared buffer in PC memory; `card_sides`, 6873-6877). The runs are then marked dirty (`card_changed_runs`, 6797-6817).
   - The bytes are added to `PREPARING[1]` (14340-14341). That is the frame line's "copies X ms Y MB" (15516-15526, 15751-15758).
   - Whole pages, not changed dwords: `VICTORY_SEND_CHANGED` is off by default (3457-3466), since run tile1-0 broke a room with it on (3430-3432).
3. **The take** (`Host::card_take`, Z/host.rs:8763-8784):
   - `card_gather` (8723-8755) takes the dirty runs (`shadow::card_dirty`, Z/shadow.rs:1042) under QUEUE_ORDER.
   - Then `send::take` (Z/host/send.rs:442-457) copies them **a second time**, from the CPU sides into the submission's own upload memory: long runs by memcpy, short runs (256 B or less) as offset and value pairs.
   - The time is on its own line, "taking them out of the CPU sides" (Z/host.rs:7049-7056).
4. **On the card**, the plan's sync prelude runs on the drawing queue (`self.queue`, Z/host.rs:9179) ahead of the plan's lists:
   - `Own::record` (Z/host/send.rs:466-526): CopyBufferRegion from upload memory into the card copy, and one scatter dispatch per copy for the pairs;
   - a barrier, then the rehash passes over the pieces sent (Z/host.rs:9050-9076).
   - The bytes are counted in `CARD_STATS[0]` (9031): "MB sent up in N ranges".

Why step 3 exists (MEASURED, code comment, Z/host/send.rs:5-20): the card used to copy straight from the CPU sides when it reached the submission. By then later submissions' refreshes had rewritten those CPU sides, so earlier shaders read later bytes. The comment says that for the title's own CPU writes this is as on the console. The trouble came from the title's buffer copies, which we perform at prep. **Section 2 rests on the same split.**

### 1b. Numbers per kind (MEASURED, per frame, in play)

| Kind | Counter (log line) | S, 256 lists (225710) | X, 32 lists, RT (231622) |
|---|---|---|---|
| Frame | frame line | 32.9-102.4 ms, median 56.1 | 73.6-177.3 ms, median 82.2 |
| Prep thread | "that thread worked" / title "waited at presents" | 54.7-59.1 ms / 37-43 ms (last 8 lines) | 72-89 ms / 55-67 ms |
| **Copies up: refresh, fills, our copies, asking** | frame line "copies" | **8.5-18.3 ms (median 10.8), 48.8-99.2 MB (median 62.4)** | **14.2-38.8 ms (median 15.9), 140.6-247.9 MB (median 156.8)** |
| **Sends: CPU side → upload memory** (card copies only) | "bytes of submissions' own sent up" | **12.7-31.3 MB (median 25.5), 1.4-2.2 ms (median 1.9)**; 109-1,237 runs, 20k-568k pair words | **58.4-95.3 MB (median 62.2), 3.4-6.1 ms (median 3.9)**; 2.1k-6.3k runs, 0.68-1.24 M words |
| Bytes reaching card copies | "host copies in the card's memory ... MB sent up" | 16.5-36.6 MB (median 28.1) in 8.8k-136k ranges | 58.4-104 MB (median 69.0) |
| Title bytes under flights' writes (`merge_under_writes`) | "title bytes put in under flights' shader writes" | 0.1-5.0 MB (median 2.8), 22-443 pages, 98k runs | 0.1-3.9 MB (median 1.8) |
| Textures (title → staging, detile) | frame line "textures" | 0.0-8.6 ms (median 0.2), 10-145 MB (median 17) | 0.0-3.5 ms (median 0.2), 12-47 MB (median 19) |
| Our title copies at their place in lists | "title buffer copies at their place" | 39-231 KB | 96-270 KB |
| Fills and copies done on the card (card steps) | "steps done on the card" | 11-174 KB | 31-161 KB |
| Refreshes served on the card from writers' copies | "served on the card" | 5-168 KB | 0-250 KB |
| Copying back (context) | frame line | 17.3-29.1 ms (median 23.8), 16.8-39.9 MB | 19.5-42.5 ms (median 28.0), 44-81 MB |
| Lists in the air, peak | "present drain" | median 109 (most 132-159) | median 65 (61-96) |
| Card busy | "the card's clock" | 34-46 % (22-43 ms a frame with nothing of ours queued) | 35-56 % |

- MEASURED, fits over the in-play lines:
  - S: copies ms = 0.46 + 0.163 x MB (r = 0.85); send ms = 0.77 + 0.043 x MB (r = 0.91).
  - X: copies ms = -8.2 + 0.157 x MB (r = 0.76); send ms = 0.01 + 0.061 x MB (r = 0.87).
  - The marginal cost is about 0.16 ms per MB of copies (asking included, since asking grows with the bytes) and 0.04-0.06 ms per MB of sends.
- MEASURED: the task's ranges ("9-14 ms, 50-80 MB" for S, "16-23 ms, 165-205 MB" for X) fit inside these. The full spans are wider: S 8.5-18.3 ms, X 14.2-38.8 ms.
- MEASURED: in both modes the prep thread is the critical path (title threads wait 37-67 ms a frame at presents). A prep saving shows up 1:1 in frame time until another limit binds. In S that limit is the relay: "was 41-48 ms landing in all" in the late lines, so S's frame gain is capped at about 7-11 ms until Z1 lowers the copy-back. In X the next limit is about 30 ms away.
- MEASURED (other run, MAX-PREPSPLIT-RUN, cap 256, 55 MB of copies):
  - The front-span refreshes are 8.6-9.0 ms of the about 10.5 ms of copies; steps (copies, fills, placed) are 1.5-1.7 ms.
  - Thread time: refresh asking 1.6 ms on the submitting thread + 8.7 on helpers; memcpy (take) 1.65 + 5.92; stale_runs 0.22 + 1.65.
  - The fills, 11.5k steps a frame, cost 0.65 ms of step overhead.

### 1c. By kind of resource

- **Buffers** (refresh into host copies): nearly all of the copies MB. About 45 % goes to copies in the card's memory (CPU side, then upload, then card: two CPU copies). The rest goes to copies in PC memory (title, then host copy, which the card reads over PCIe: one CPU copy).
  - GUESS: by MAX-ZEROCOPY-1's inventory, that rest is mostly 4 MiB "windows" outside buffers and copies under the 64 KiB card minimum (`VICTORY_CARD_BUFFERS_MIN_KB=64`). The split is not printed: the copystat and prep-split lines are off in both exes.
- **Fills** (title → the list's own memory, for draws): inside "copies". 15 % of the copies' time in MAX-PREPSPLIT-RUN, including our title copies.
- **Placed copies, our title copies, card steps**: 0.1-0.5 MB a frame in all (table rows above). Small in bytes, but they carry the ordering hazard of section 2.
- **Textures**: a separate figure, 0.2 ms median in steady play in both modes. Title textures are tiled, so they cannot be read in place (section 3). They are not part of this design.

---

## 2. The ordering problem, stated exactly

### 2a. Statement (DESIGN, from the MEASURED path above)

For plan P:
- **take(P)** is the moment `card_take` runs on the prep thread. P's steps were done on the CPU just before it (Z/host.rs:11268, then 11325-11329 per R3-1c).
- **exec(P)** is the moment P's sync prelude runs on the card.

Today the card copy at the start of P holds **title memory as of take(P)**, outside ranges under flights in the air, plus the GPU writes of earlier flights already on the card. With 100-256 lists in the air (S median peak 109 lists), exec(P) comes up to about one frame after take(P) (GUESS, from lists in the air and submissions a frame).

A pull that reads title memory at exec(P) sees **title memory as of exec(P)**. Between the two moments, title memory can be changed by:

| # | Writer between take(P) and exec(P) | What a console GPU would see at P's execution | Rule |
|---|---|---|---|
| W1 | **The title's own CPU writes** (and DirectStorage reads completing into title pages) | The value at execution, or a mix if the title races (KIT, 2c) | Nothing needed. The contract makes the title synchronize. A page written again is re-listed by the next take (the journal stamps after the asking) |
| W2 | **The title's GPU commands that we run on the CPU at prep of a later plan Q > P**: `Step::Copy`, free `Step::Placed`, the CopyMemoryToMemoryX fallback (Z/list.rs:1773-1797) | Not Q's result: on the console Q's commands run after P | **Must be prevented** (2d) |
| W3 | **The relay's CPU landing** of a flight N < P that was still in the air at take(P) | N's writes, since N ran before P | Pages under the declared writes of any flight in the air at take(P), any copy or any kind of writer (`writes_title`, Z/host.rs:4404-4440), are left out of the pull and keep today's path. This is the same exclusion the refresh uses today (`update_around`, `merge_under_writes`, refresh from writers) |
| W4 | Our bottom-of-pipe label writes and read-backs of flights N < P | N's writes | Same as W3 (writer kinds `WRITES_BOTTOM`, `WRITES_READ_BACK`) |
| W5 | Remaps of the title's views under P | Title's responsibility | MEASURED: "views moved before the fence ... 0.0 touched their pages" in every line of both count runs at the shop front. Driving is not covered (Z1 G8) |

### 2b. How often the title writes a listed page again before the flight runs (MEASURED, journal counters)

- The only counter of this kind that exists today is Z1's "would blend (page-level upper bound)" (Z/host/inplace_land/checks.rs:26-29). It counts pages of in-scope, GPU-written candidates that the write journal noted written after the plan was made, looked at when the fence is seen (earlier landings count too).
- S-log, 23 in-play lines: **73 of 7,927 page-frames (0.9 %)**. Per line the share is 0-5.5 % (22.3 of 404 pages at 20:58:22, while arriving). **0-0.2 % in the last 10 lines** (steady).
- This counts GPU-written pages, not upload pages. For upload pages the rate is the named blank {REWRITE_TAKE_EXEC} (U0 item 4).
- Under option E (below), these rewrites cost nothing. Under R3-1 as written, nothing is gained either: R3-1 snapshots **every** listed page at the take (R3-1a), not only the rewritten ones (see 2d-a).

### 2c. What the console contract says (KIT)

- **The GPU reads memory when the work runs, after a cache invalidate at the top of the pipe.** The title must finish and flush its CPU writes before that.
  - [kit-ref:798aa357], "[REDACTED: kit quote]": the CPU is listed as a producer. For a constant buffer the CPU updates, the guidance is a K-cache and L2 flush at the top of the pipe once per kickoff, and the consumer reads after the barrier and the invalidate. It never describes data being captured at submission.
  - [kit-ref:3f277511], "Cache coherency" (Series): the GPU's caches are not coherent with the CPU. L0 and L1 must be invalidated when the earlier access may have been a write. Acquire operations happen at the top of the pipe, release operations (flushes with a fence write) at the bottom.
  - [kit-ref:0238014e], "[REDACTED: kit quote]": for memory the CPU wrote, the CPU caches (for non-coherent memory) and the GPU caches must be flushed before the GPU reads. Non-coherent GPU reads go to DRAM and do not look at CPU caches.
- **The title may feed the GPU data after submission.** A command list can wait in the command stream on a 32- or 64-bit value in memory and run later commands only once the condition holds ([kit-ref:2e0f7eb3]; the Series engine choice is in [kit-ref:5da07c13]). A queue can wait on a fence, with top-of-pipe flushes after the wait ([kit-ref:17fbac21]). So the contract has no "snapshot at submit". Reading at execution is the faithful model; a prep-time snapshot is a host artifact.
  - DESIGN note: we settle before preparing a list that waits on an unmet value (settle reason "a wait for a memory value", 0.0 in these runs). Data written before the label is therefore in title memory before take(P), and so before exec(P). No regression.
- **Writers take turns.** For cached non-coherent memory the title must give exclusive write access with synchronization, and treat 64-byte lines as the unit ([kit-ref:2ab7229e], cached garlic rules 3-4). DESIGN inference: a title write into bytes that an in-flight list reads is a race on the console too. Its outcome is not something the title can rely on.
- **Conclusion (DESIGN).** The contract makes none of the options (a), (b) or (c) below necessary for the title's CPU writes (W1). It does make it necessary that the title's GPU commands are applied in queue order relative to the pull (W2-W4).
  - Today's take is already not a submit-time snapshot. Prep runs about 15 submissions behind the title's submit (MEASURED: "15.3-16.7 in the line when one was added"). So today's snapshot already includes title writes made after the title submitted. Option E widens that same legal window to exec(P).

### 2d. Options and their cost

**(a) The snapshot rule of revision 3** (R3-1: a CPU copy of every listed page at the take into P's upload memory, applied on the card through `gen` and the F ring).
- Cost (DESIGN): 4 KiB of CPU memcpy per listed page per take. It replaces today's two CPU copies (refresh, then send) with one. It saves about the send part (0.04-0.06 ms per MB, 1b). The memcpy from title memory and the asking stay.
- The task's variant, "copy only the pages the title writes again before the flight runs", needs the write caught before it lands (a guard fault that copies the page's old contents into P's snapshot).
  - Cost: one protection change per listed page per plan, plus about 14 µs per fault. MEASURED in MAX-PREPSPLIT-RUN: 562 faults took 7.69 ms on title threads. THEIRS ([#3556](https://github.com/trustno1-coder/VIctory-NVIDIA/discussions/3556) GUARD_LEARN): protection changes take 5-15 ms a frame.
  - **Not viable, and not needed under 2c.**

**(b) A card-side copy issued at prep on a separate copy queue** (into a staging ring in card memory). P's prelude waits on its fence, then copies staging into the card copy.
- Queue order allows it.
  - MEASURED (code): we already run a HIGH-priority copy queue for the relay's fetches (Z/host.rs:9363-9404, 9682-9690).
  - D3D12 queues run independently. Only fences order them (https://learn.microsoft.com/en-us/windows/win32/direct3d12/user-mode-heap-synchronization, untrusted).
  - A cross-queue GPU wait can leave a queue idle waiting and delay later work; HIGH priority helps (https://danglingpointers.com/post/copy-queues/, untrusted).
- Cost:
  - MEASURED round trip of our copy queue (card to PC, in game):
    - S: 8-10 fetches a frame, 3.3-4.3 ms in all, so **0.35-0.5 ms each for about 8-10 MB**.
    - X: 10.3-12.5 fetches a frame, 5.5-9.0 ms, so **0.5-0.8 ms each for about 17-21 MB**.
    - GUESS fit: about 0.1-0.2 ms fixed plus about 30-40 GB/s. The PC-to-card direction is not measured (T2).
  - Staging of about 1-2 frames of pulled bytes: S 30-70 MB, X 70-200 MB of card memory (GUESS).
  - A later plan's early CPU write (W2) into a page of P's pending copy must wait on that copy's fence on the CPU (0.1-0.8 ms per occurrence).
  - Semantics: prep time plus the queue's latency. That equals today's, so it does not depend on 2c.

**(c) Versioned card copies.** Each plan would see its own version of a card copy.
- Shaders reach card copies through addresses and descriptors we write from the title's records (`descriptor` mirror). A version per plan means rewriting the descriptors and root addresses per plan, plus memory times the versions in the air.
- **Rejected.** A per-plan version of only the changed pages is (b).

**(E) Execution-time pull (DESIGN, recommended).** P's prelude reads the listed pages in place from the title's opened parts and writes them into the card copy. There is no CPU memcpy, no staging and no extra queue. Rules:
1. **Scope per page at take(P):** on an opened part (section view through our whole-section view today; private memory later, section 5 U3); not under the declared writes of any flight in the air (W3/W4: the same set the refresh excludes today); in a copy in pull scope (section 5 U1 or, for Z1, a CARD block).
2. **W2 hazard, our early writes:** every CPU-executed write of ours into title memory (`Step::Copy`, free `Step::Placed`, the CopyMemoryToMemoryX fallback, any `Step::Run` that writes) checks its destination pages against a registry of unconsumed plans' pull pages before writing.
   - If it hits: in U1 the step waits until that plan's prelude has run (a fence signalled right after each prelude; counted). In U2 the destination is a CARD block, and the write is never done early (section 4).
   - U0 counts how often it would hit ({OVERTAKE}). If it is not about 0, the step is done on the card at its place instead (card steps) for pull-scope destinations.
3. **The pulled pieces are rehashed** in the same prelude, as sends are today (Z/host.rs:9050-9076). Otherwise a later compare would take pulled title bytes for shader writes.
4. **The journal stamps** listed pages "taken" at take(P), as `copy_stale` does. A title write after the asking is listed again by a later take. A page read in place after a newer title write is therefore pulled twice, never missed.
5. **Torn reads** (section 4): a race the contract excludes. The next plan repairs it.

- Cost:
  - Card time = pulled bytes / about 45 GB/s.
    - MEASURED (G/): reads from title memory run at 45 GB/s whatever the pattern, when many threads stream (ZEROCOPY-GATE 4a).
    - THEIRS (xcl #2844): with many threads, imported-heap loads come close to the driver-heap rate (2x slower at 65,536 threads, 10x at 1).
    - So: S 8-20 MB → 0.2-0.45 ms; X 21-48 MB → 0.5-1.1 ms. The card is 34-56 % busy, so this is hidden (GUESS).
  - CPU: about 8 B per listed page in a page list (about 100 KB a frame) plus one dispatch per destination copy (about 200-400 a frame, 0.4-1 µs each to record: MEASURED, ZEROCOPY-GAP P3 (a)).
- What E does not save: the asking (write watch, journal, guards) and the `merge_under_writes` path for pages under flights.

**Pick: E**, with (b) kept as a fallback mode for copies whose pages the title is seen rewriting inside the plan's own read ranges between take and execution (U0 item 4).
- If that count ({REWRITE_OWN_READS}) is about 0, the title keeps the contract and E is safe.
- If it is not, the title relies on something we do not model (for example frame pacing by present), and those copies need prep-time semantics, through (b).

---

## 3. Reading in place with NO copy at all (the draw binds the title's pages)

### 3a. What D3D12 allows for a placed resource on a heap opened from an address

- **The heap.** KIT, PC API page mirrored in the kit ([kit-ref:c8c880df], the same as https://learn.microsoft.com/en-us/windows/win32/api/d3d12/nf-d3d12-id3d12device3-openexistingheapfromaddress):
  - it is described as [REDACTED: kit text] that can outlive a GPU fault;
  - it wraps the whole VirtualAlloc region;
  - it may hold placed and reserved resources, under flag restrictions the app cannot choose.
  - DESIGN note: nothing on the page promises performance.
- **MEASURED, earlier probes recorded in Z/inplace.rs:1-36:**
  - `OpenExistingHeapFromAddress1` opens any committed part, and parts may overlap. Every page must be committed with one protection.
  - The heap is a custom heap in PC memory (write-back, pool L0), shared and cross-adapter shared, 64 KiB aligned.
  - A buffer in it needs `ALLOW_CROSS_ADAPTER`. Unordered access is allowed (`inplace::place`, Z/inplace.rs:348-355).
  - **A texture must be row-major with one level.**
  - **Tile mappings into such a heap are refused and remove the device.**
  - While the heap stands, the title's `VirtualFree` and `VirtualProtect` on those pages fail with error 87 (Windows).
- THEIRS (fxceless #1387, RTX 3070):
  - `OpenExistingHeapFromAddress1` takes one view, not several. Even two adjacent views of the same section in order are refused. So "a range the title maps page by page cannot be one heap".
  - Opening the whole page-pool section by file mapping pins it all: 3,977 MB, 4.2 s, then out of memory on a 16 GB PC.
- THEIRS (gabrielecabrini, #4425, Proton): private memory opens in place only when committed whole and plain. A guarded or reserved page silently detaches the whole part. A decommit and recommit under an open private part splits card and CPU silently. Section views refuse the decommit.

### 3b. What breaks if a draw binds the opened part

- **Formats and layouts:** title textures are console-tiled. An opened heap takes only row-major single-level textures, and tiled resources remove the device. **No texture can be bound in place** (MEASURED rule above; KIT: the page notes restrictions it does not list).
- **Address order:**
  - Section-view memory is opened through our own whole-section view, so GPU addresses follow section offsets, not the title's addresses.
  - A title buffer whose pages the title mapped from scattered section offsets has no single contiguous GPU range. THEIRS (#1387) found the 174 MB constants heap mapped out of order in 3 calls on one dump.
  - MEASURED (S-log, Z1 checks): **every** in-scope block (4,329-4,334 of 4,329-4,334) sits on a section page shown at more than one title address.
- **Alignment:**
  - A placed buffer starts at a 64 KiB heap offset, so a title buffer starts at a bias inside it.
  - CBVs need 256-byte-aligned addresses: the raw twins of today stay.
  - A buffer that crosses a part boundary needs a part that covers it whole (parts may overlap).
- **Descriptor counts:** one heap and one placed buffer per part. Every descriptor and root address pointing into title memory must be translated to (part, offset) at record time. Today it points at a host copy.
- **Residency:** opened pages are locked into RAM. Z1's parts are 230 MB in count run 2. The title cannot decommit, protect or free them while open.
- **Speed (the decisive point):**
  - THEIRS (xcl #2844, RTX 5070 Ti; https://github.com/xcl-dev/xcl/pull/2844): GPU loads and atomics on imported pages are an order of magnitude slower than on a driver CUSTOM L0 heap **in the same PC memory**. Probe: loads 0.032 against 0.003 ns at 1 "box", 3.44 against 1.70 at 65,536. A replayed world frame took 1,427 against 165 ms (8.7x), and hot programs ran 18-39x slower. Write watch and the cross-adapter flags are not the cause.
  - THEIRS: FX #1083, `VICTORY_INPLACE=1` raised GPU time from 102 to 141 ms (RTX 3070). fxceless #1387, point 4: constants in place cost more than the copies saved.
  - Ours, earlier (MAX-ZEROCOPY-1, not re-run here): `PORT_CONSTANTS` raised GPU wait on this 5080 from 38 to 119 ms.
  - MEASURED (G/): a streaming compute read with many threads reaches 45 GB/s.
  - GUESS: imported pages are fine for wide streaming passes and slow for the dependent, scattered or scalar loads that draws make.

### 3c. Share of the 50-205 MB that could be bound with no copy

- **Recommended: 0 %.** Draws would read imported pages, which THEIRS measured slow even against PC-memory driver heaps. So even the copies already in PC memory (about 55 % of the copies bytes) gain nothing by binding the title's pages instead.
- Upper bound if T4 (section 5) found the imported part as fast as a driver upload heap for draw-like reads on this card: GPU-read-only **buffers** in PC-memory host copies, on memory that opens as one contiguous part. Named blank {BIND_SHARE} (U0 item 1 splits the bytes; T4 decides).
- The existing switch `VICTORY_INPLACE=1|2` (Z/inplace.rs:65-90; `Shadow::update` returns 0 for those copies, Z/shadow.rs:6231-6233) is this "no copy" route. Its own doc says not to combine level 2 with late wait.

---

## 4. Interaction with the ownership table (revision 3)

States (DESIGN). Z1's CPU / CARD / RETURNING / CHANGING, plus one new state for this design:
- **PULLED**: a card copy (or block) that no shader write has been declared into. Its card side is fed only by in-place pulls; its CPU side is frozen.
- At the first declared write it is handed back (section 5 U1). CPU paths never read a PULLED copy's CPU side (as R3-2's table rules for CARD blocks).

**Is a torn read possible?**
- The pull reads a page while the title may store into it. So the card copy can get a mix of old and new values at sub-page level.
- GUESS: aligned 32-bit dwords do not tear. An aligned CPU store is atomic, and a snooped PCIe read returns a coherent copy of each cache line. I found no document that guarantees this. The two hits (https://stackoverflow.com/questions/70216072, https://community.intel.com/t5/Software-Tuning-Performance/What-is-the-semantics-ordering-atomicity-of-concurrent-PCIe/m-p/1536886, untrusted) ask the same question unanswered.
- Structs larger than a dword can come out mixed.

**Does the contract allow it?**
- KIT (2c): a title write into bytes an in-flight GPU read uses is a race on the console. The cached garlic rules ask for one writer at a time and synchronization (graphics-memory-overview, rules 3-4). The coherency papers make the title flush before the GPU reads.
- So a torn pull happens only where the title races, and a console GPU could see a mix there too.
- The journal lists the page again (the write's stamp is after the take's asking), so the next plan pulls the final value. MEASURED, the scale of the window: the proxy in 2b, 0-0.2 % of pages in steady play.

**What does the title see?**
- **Nothing.** A pull only reads title memory; it never writes it.
- For CARD blocks, the store pass writes only dwords the shader changed. MEASURED (G/): plain whole-dword stores never undid a CPU store to another dword, 0 in 10.3 billion (PARTS AND MIX P6) and 0 in 6 runs (GATE TEST 1).
- After a torn pull, the title's next write is pulled by the next plan, so the title's own view of title memory never depends on the pull.

**CPU-owned blocks (Z1 CPU state).** Unchanged: today's refresh and send path. The pull never touches them. W3/W4 send pages under in-air writers there.

**CARD blocks (Z1 lease) with E: the simplification (DESIGN).**
- At P's prelude every earlier plan's store pass has run on the same queue. Each wrote title memory and the twin for every dword it stored, and the 2d rule merges partial dwords on the card.
- So s = title read in place equals r = twin, except where the title's CPU wrote since. The pull rule becomes: `if d in forced(P): nothing; else if s != r: card[d] = s; twin[d] = s`.
- R3-1's `gen` slots (90 MB of card memory), the F ring, the `newer16` test and the 8-try deferral re-listing are not needed.
- One rule replaces them: **none of our early CPU writes may go into CARD blocks.** A placed copy into a CARD block is never `free` (that changes Z/host.rs:13340). `Step::Copy` and the CopyMemoryToMemoryX fallback into CARD blocks run on the card at their place, as forced runs. R3-11 item 3 says early writes into hot blocks are mostly not happening already.
- R3-1e tests 1, 3 and 5 still apply. Test 2 becomes "a later plan's placed copy into a CARD block is not seen by an earlier plan". Test 4 holds trivially.
- Behaviour change against R3-1: a title write made after take(P) and before exec(P) is seen by P (legal under 2c, as R3-1b's counter-reset example shows from the other side).
- **This needs an independent refute before it replaces R3-1.**

---

## 5. Staged plan

### U0: count only (DESIGN). Switch `VICTORY_UPLOAD_COUNT=1`, launch only, default 0

Nothing changes in behaviour. One line every 5 s: "upload in place (count only): ...". Counters per frame:

1. **Copy-up split.** Refreshed bytes and memcpy ns, by:
   - (destination) card copy / PC-memory copy / fill / our title copy / placed copy;
   - (memory) section view with a part possible / private committed whole and plain / other;
   - (under writers) yes or no.

   Hooks:
   - `take_now`, `copy_now`, `take_landed_in` (Z/shadow.rs:6557-6750): `self.card.is_some()`; memory kind from `inplace::page_sections` and `private_whole` (Z/inplace.rs:123); "under writers" from the busy list in `update_around` (6266-6300).
   - `Step::Fill` and `Step::Copy` in `run_deferred` (Z/host.rs:13291-13337).
   - The same split for send bytes in `send::prepare` (Z/host/send.rs:385-406).
2. **Read-only share.** The bytes of (1) in copies with `written() == false` (Z/shadow.rs:6820), never looked at, and with no declared write in the last 2 s. These are the PULLED candidates.
3. **What a pull would have moved.** At `card_take` (Z/host.rs:8763-8784), for the dirty ranges of PULLED candidates: whole 4 KiB pages, bytes, distinct 64 KiB blocks, and the parts needed beyond Z1's (bytes that would be locked).
4. **Rewritten between take and execution.**
   - At `card_take`, keep (plan, the pull-scope pages, the asking's stamp `now`).
   - At the plan's consumption (`card_done`, Z/host.rs:9329), count the pages whose journal write stamp is newer: {REWRITE_TAKE_EXEC}. This is an upper bound, since it runs to the fence and not to the prelude.
   - Of those, count the pages inside the plan's own refresh ranges (pages its draws read): {REWRITE_OWN_READS}.
5. **Our overtaking writes.** For each CPU-executed write of ours into title memory (`Step::Copy`, free `Step::Placed`, the CopyMemoryToMemoryX fallback), the destination pages that are in an unconsumed plan's pull-scope pages: count and bytes ({OVERTAKE}).
6. **First writers.** PULLED candidates that get their first declared write (Z/host.rs:8733 `declared`) a frame: {FIRST_WRITE}. Each would cost a hand-back in U1.
7. **Asked MB.** MB asked of the write watch a frame, by memory kind. This is today's diagnostics-only `wanted_kib`, needed for the later stage U4.
8. In the same run, `VICTORY_PREP_SPLIT=2`: the take (memcpy) / asking / stale_runs thread time, so the memcpy share of this exe is measured, not taken from run 142415.

The run: eye-free, rides on the next count run (Z1 count run 3). One launch per console mode at the configs above: S at 256 lists, X at 32 lists with RT. The answer is in the first 2 minutes in the world. Then STOP-RUN.

### Card tests (G/, under BUILD-HOLD, no game on the card; new test module beside `mix.rs`)

- **T1, pull rate for sparse page lists.**
  - Title memory as 32 or 256 parts of 2 MiB (slot table (b), as PARTS AND MIX). Page lists of 4 KiB pages: dense (all of 64 MiB), sparse (1 in 8 at random), runs of 16.
  - One dispatch per destination copy, 200 and 400 destinations, a gather shader (one group per page).
  - Report GPU ms, GB/s and CPU record ms. Also a variant that writes a second copy into a PC-memory buffer (the hand-back form).
  - Pass: at least 35 GB/s for sparse lists, CPU record at most 0.4 ms for 400 dispatches.
- **T2, copy-queue latency** (for option b). HIGH-priority copy queue, submit to fence, for 64 KiB, 1 MiB and 8 MiB from a title part into card memory. Measure idle, and while the drawing queue runs a 20 ms load, plus the cost of a cross-queue `Wait` on the drawing queue when already signalled.
- **T3, race.** Three CPU writer threads (as GATE TEST 1) store into listed pages while the pull reads them.
  - Check: every dword the card copy holds is a value some CPU store wrote at some time (no torn dwords).
  - Count mixed 64-byte lines (for information).
  - Check that the next pull after the writers stop leaves the card copy equal to title memory.
- **T4, draw-like reads (answers 3c on this card).** Index-driven gather reads of 16-64 B, a few threads and many threads, from: an imported part, a driver CUSTOM L0 heap in PC memory, an upload heap, and card memory. If imported is within 1.5x of the driver heap at draw-like widths, {BIND_SHARE} can be reconsidered; otherwise "never bind in place" is confirmed on our card.

### U1: the pull for read-only card copies (DESIGN). Switch `VICTORY_UPLOAD_PULL=1`, launch, default 0

Built only after the U0 gates G-U1 to G-U4 (verdict) and T1/T3 pass.

1. **Scope:** card copies that have never been written (as U0 item 2) for at least 2 s, whose title range lies in opened section-view parts. Parts come from Z1's slot table and page map (Z1 P4); none is opened beyond the budget.
2. **At take(P):** list the journal's written pages of these copies that are not under writers (W3/W4). Write the page list; stamp the pages taken. Skip the refresh memcpy and `send::take` for them. Their CPU side stays frozen (state PULLED).
3. **In P's sync prelude**, after the sends and their barrier: one gather dispatch per destination copy (source slot and offset to destination offset, 4 KiB per group), then the rehash over the pulled pieces with the sends' pieces.
4. **Our early writes** into a PULLED copy's pages wait for the prelude fence of every unconsumed plan whose list holds those pages. Counted; expected about 0 by G-U3. A copy hit more than once in 10 s leaves the scope.
5. **First declared write into a PULLED copy (hand-back):** settle until the previous plan's prelude has run (a counted settle), copy the whole copy title → CPU side on the CPU, and send it back to today's path for good. The journal still lists the pages written since the last pull, so the CPU path sends them. GUESS: rare in steady play; {FIRST_WRITE} measures it.
6. **Frame-line counters:** pulled MB, pages, dispatches, prelude ms on the card; settles and hand-backs.

Tests (WARP, host): the pull gives title memory as of execution; a later plan's CPU title copy into a pulled page is not seen by an earlier plan (W2); pages under an in-air writer are not pulled (W3); the hand-back leaves the CPU side equal to the card copy; no CPU path reads a PULLED CPU side (a canary, as R3-2).

The run that judges it, A/B in one launch, `VICTORY_UPLOAD_PULL` as a live switch: the copies ms and send ms against the counters; frame time; the picture at the stretch spot and the faces.

### U2: Z1 CARD blocks read in place

After Z1's store run passes and a refute of section 4. It replaces R3-1's snapshot with an in-place read of s and removes gen, the F ring and deferrals. Its gain is in Z1's simplicity and memory (90 MB of `gen` slots), not in milliseconds.

### U3: wider scope

- Private memory under the testers' rules: committed whole and plain only; a sentinel round trip after each open; lift guards before opening; settle and **close** the part on every call that can change backing (WORKBOARD 23:25, 23:34).
- The PC-memory copies (windows) folded into card copies with a pull (MAX-ZEROCOPY-1 class D).
- Fills from title pages pulled on the card.

### U4 (not designed here)

Find changed pages on the card (compare the title's pages read in place with the card copy) instead of asking the write watch. This is the only route to most of the 9-23 ms. Its card cost is asked MB / 45 GB/s, which U0 item 7 measures. The card has 22-56 ms a frame with nothing of ours queued.

### Expected ms saved per frame (DESIGN, GUESS ranges; assumptions named)

Assumptions:
- **A1.** U1's pullable bytes = card-copy bytes sent today x f, with f = the share on section-view parts, in never-written copies, not under writers, assumed 0.3-0.7. S median 28 MB, X median 69 MB.
- **A2.** Saved prep-thread time per pulled MB = the refresh's memcpy and bookkeeping, 0.04-0.10 ms/MB, plus the send's 0.043-0.061 ms/MB (MEASURED fits, 1b), so **0.08-0.16 ms/MB**.
  - Low end: only the memcpy share, 38 % of the 0.16 ms/MB marginal.
  - High end: everything but the asking.
- **A3.** The prep thread stays the critical path (MEASURED today). In S the relay caps the gain at about 7-11 ms until Z1 lowers the copy-back.
- **A4.** The pull's card time (bytes / 45 GB/s, 0.2-1.1 ms) is hidden by the card's idle time.

| Stage | S (256 lists) | X (32 lists, RT) |
|---|---|---|
| **U1** (read-only card copies, section views) | 8-20 MB x 0.08-0.16 = **0.7-3.1 ms** | 21-48 MB x 0.08-0.16 = **1.7-7.7 ms** |
| Ceiling of any in-place pull that keeps the asking: every copy-up byte in scope, memcpy and bookkeeping share of the copies' time 0.32-0.56, plus all sends | 10.8 x (0.32-0.56) + 1.9 = **5.4-7.9 ms** | 15.9 x (0.32-0.56) + 3.9 = **9.0-12.8 ms** |
| U4 ceiling (asking gone too) | up to about 12.7 ms (copies + sends, medians) minus the card cost | up to about 19.8 ms minus the card cost |

The S-mode U1 range is within the noise of one run (frame median 56 ms, range 33-102). Judging it needs the A/B in one launch.

---

## 6. Statements I could not verify

1. The split of the copies bytes between copies in the card's memory, PC-memory copies, fills and our copies, and the share on openable memory. The exes run without copystat and prep split. I inferred about 45 % for card copies from "sent up" against "copies". The two counters count different things (sent bytes are whole stale pages of card copies; copies MB also counts fills and PC copies).
2. That memcpy is 38 % of the refresh's thread time in these runs. That figure is from run 142415 (55 MB, cap 256), not from 225710 or 231622. Nor do I know that wall time shrinks in proportion when memcpy goes.
3. That exec(P) comes up to about one frame after take(P). I inferred this from lists in the air and submissions a frame; it is not timed.
4. That the console contract makes no promise of a submit-time snapshot. I read the pages cited in 2c and found none. The coherency papers are partly Xbox One papers (caches-and-coherency, gpu-memory-access); the Series page (gpu-synchronization-scarlett) matches them, but I did not find a Series page that states the read time in so many words.
5. That the title never relies on present back-pressure for buffer reuse. U0 item 4 ({REWRITE_OWN_READS}) is the test. Today's prep-time snapshot already sits about 15 submissions after the title's submit, and the picture is right, which suggests it does not.
6. That every bottom-of-pipe and fence path signals only after our landing (R3-13 item 1). Not re-checked. Both E and R3-1 rest on it.
7. That aligned dwords do not tear under a PCIe read racing a CPU store. No source found (Exa results unanswered). T3 tests it.
8. That the copy queue's PC-to-card latency matches the measured card-to-PC fetch latency (0.35-0.8 ms). T2.
9. The 45 GB/s read rate for sparse 4 KiB page lists spread over many parts and destinations. G/ measured dense 64 MiB and many-part stores, not gathers into 200-400 destinations. T1.
10. That `Step::Run` writes only through the CopyMemoryToMemoryX fallback (Z/list.rs:1787 is the only `defer(` caller I found). Any future `defer` that writes title memory joins rule E-2.
11. That PULLED copies rarely gain a first writer ({FIRST_WRITE}), and that the hand-back settle (a wait for the card to reach the previous plan) is affordable when they do.
12. THEIRS figures (xcl #2844, fxceless #1387, FX #1083, the testers' private-memory results on #4425): read from the cited pages or WORKBOARD entries, not reproduced. The earlier `PORT_CONSTANTS` 38 → 119 ms figure on our 5080 is from MAX-ZEROCOPY-1, not re-checked.
13. The section 4 claim that E makes `gen`, the F ring and deferrals unnecessary for CARD blocks. It is reasoning that rests on: the store pass landing every GPU write to a CARD block in queue order (including partial dwords through 2d); our early writes being kept out of CARD blocks; and R3's other rules. It has not been refuted or tested.
14. Whether `VICTORY_SEND_OWN=0`'s old failure (the card copied from CPU sides that later preps had rewritten) had any cause besides our own steps and refreshes. The code comment says so (Z/host/send.rs:5-14); I did not find the run behind it.

---

## REFUTE (independent)

What was done: read only (2026-12-01). No code edit, no build, no cargo, no game, no card test, no post, no push. Nothing above this heading was changed.

Sources: the code graph first, then the worktree `W\build-zerocopy` at bfed02242 (Z/ as above) and `W\build-zerocopy-store` (read only); the kit, GDKX 10.0.26100.9661 (pages named, in my own words); Exa (URLs given, untrusted); S-log as in the header. Labels as in the header.

### Verdict: BUILD WITH CHANGES

- U0 (count only) and card tests T1-T4: build, with the changes below.
- U1 (the pull): not cleared by this document. Its four gates do not test the one thing that can break the picture (P0-1), and its scope may hold almost no bytes (P0-2).
- Section 4 (dropping `gen`, the F ring and deferrals): do not build on it yet. I could not break its store order, but it inherits P0-1.

### Objections, ranked

**P0-1. The ordering argument proves "no snapshot at submit". It does not prove that a read any time later is unobservable. The console bounds the delay; option E does not.**
- KIT: the system stalls the title on purpose so that render latency cannot grow without bound; with the newer presentation calls that stall happens at the frame event wait, and before that the driver did it at the present (kit page [kit-ref:1a1188b2], "[REDACTED: kit text]" and the note after "Solution"). So on the console the gap between a submission and its run on the GPU is held to about a whole number of frame intervals. A title can count on that, with no fence.
- MEASURED (code): our late wait at stage 3 does not settle at a present (Z/host.rs:3830-3843). MEASURED (S-log:19447): present drain 0 of 17 frames; "title held at its present until frame -1 landed" 0.00 times; lists in the air peak 115.7, most 125, cap 512, at 16.0 submissions a frame (S-log:19446). Nothing but the list cap holds the card's delay.
- Timeline:
  1. Frame N: the title writes page X = v1 and submits list L (its draw reads X).
  2. Prep: take(P). Today the bytes v1 are copied into P's own upload memory. Under E only the page number is listed.
  3. Frame N+1 or N+2: the title writes X = v2 without waiting on any fence, as a ring sized by the platform's latency bound may do.
  4. The card reaches P's prelude, a frame or more after step 2. E reads X = v2. L draws frame N with later data. Today it draws with v1.
- Whether this title does step 3 is a GUESS. MEASURED hints that it happens at times: 0.9 % of GPU-written candidate pages were rewritten between plan and fence, 5.5 % in the line while arriving (section 2b).
- In-house history: before `VICTORY_SEND_OWN` the card read the CPU sides when it reached the submission, and shaders read later bytes; the fix was the take-time copy (Z/host/send.rs:5-20). The comment puts the cause on our own buffer copies; the run is not found (section 6 item 14). E returns to read-at-run for the title's writes.
- A title that waits on fences or labels is safe: it is told only when the card has run the work (Z/host.rs:3774-3779). So the hazard is exactly the frame-counting title.
- Why the gates miss it: G-U2 is read in steady play at the shop front for two minutes, at whatever delay that scene has. The delay grows with load and the count is page-level.
- Changes:
  1. U0 item 4 counts rewrites up to the prelude, not the fence, at byte level inside the plan's read ranges, and prints them against the delay in presents between take and run. The run includes a drive and a scene change.
  2. U1 gets a hard rule, not a learned one: a plan whose prelude would run more than K presents after its take (K from U0) uses today's path for all its pages.
  3. U1 keeps the rewrite counter live, with a STOP-RUN line.

**P0-2. The gain rests on a scope that may be nearly empty; the numbers in hand point the other way.**
- DESIGN (U1 item 1): never-written copies in the card's memory, on section-view parts that Z1 opened.
- MEASURED by me in C2: the refreshed copies named in "refreshes under other copies' writes" are 32 copies, and 882 of 888 mentions lie in the 1,277 MB private heap, not in views. The two most named, copy #173 at 0x98bc00000 and copy #55 at 0x95d400000, are 4 MiB windows. A window is a copy in PC memory (section 1c), outside U1 on two counts.
- MEASURED (WORKBOARD 23:00): Z1's parts (230 MB) cover blocks that shaders write. A never-written upload buffer shares one only by chance. So nearly every pulled page needs a new part: 0.18 ms per 64 KiB part to open (WORKBOARD 22:53), and its pages locked.
- REVISION 3 as written leases no view block in this scene (the shown-twice rule, R3-10a, against 4,329 of 4,329; S-log:19470). If that rule stands there may be no Z1 parts on views at all.
- Their own point 3 of section 1b: in the first console mode the relay caps any prep gain until Z1 lands. So U1 can pay only in the second mode, and there f is unmeasured.
- Change: U0 item 1 splits by backing with class A private memory as its own column (per heap), and by "a part exists today / a new part would be needed (MB locked, opens a frame)". G-U1 is restated on bytes that have a part today.

**P1-3. "No CPU path reads a PULLED copy's CPU side" is asserted, not shown.**
- REVISION 3 needed a table of 17 rows for the same promise (R3-2). The rows that reach a never-written copy in the card's memory: `merge_under_writes` uses the CPU side as its reference (Z/shadow.rs:5946-5952); `title_wrote_in` (5609, 5633); `refresh_check` (6430); `stale_pages` (1103); `card_differs` (7048); `send::prepare` through `card_data` (Z/host/send.rs:388); `resend` and `card_send_whole` (6776, 6783).
- Rule E-1 sends pages under writers down today's path, which writes that same frozen CPU side. The document must say which state wins.
- Change: a table as R3-2, and the canary test, before U1.

**P1-4. A page list must outlive a take that returns nothing or a plan that is dropped.**
- MEASURED (code, cited in R3-10c): `card_gather` and `card_take` may return None after the refresh has run (Z/host.rs:8752, 8769-8775), `card_record` at 8828, and plans are dropped on the `fail` paths (8991, 9181, 9279-9292).
- U1 item 2 stamps pages "taken" and skips the memcpy. If the plan never runs its prelude, the title's write reaches no copy: a lost write.
- Change: lists are kept per copy and marked taken only when a plan holds them; a dropped plan puts the stamps back, as R3-3 does.

**P1-5. The upper ends of the ms table include the asking.**
- A2's high end, 0.16 ms per MB, is the fitted marginal of "copies", which section 1b says includes the asking. The asking is about 52 % of the refresh's thread time and E does not remove it.
- With the asking taken out the range is about 0.08-0.12 ms per MB: U1 gives 0.6-2.4 ms in the first mode and 1.7-5.8 ms in the second, before P0-2.

**P2-6. Option (b) and the tests.**
- Exa (https://learn.microsoft.com/en-us/windows/win32/direct3d12/executing-and-synchronizing-command-lists): a resource in a write state on one queue belongs to that queue until it returns to a read or common state. Z1's store pass writes the parts' placed buffers on the drawing queue. A copy queue reading the same buffer at prep breaks that rule for shared parts. Option (b) needs its own placed buffer per part, or parts that Z1 never stores into.
- "45 GB/s" is the dense 64 MiB row. The same table has 3.7 GB/s at 64 KiB and 24-27 GB/s at 1 MiB (ZEROCOPY-GATE 4a, GPU column). Sparse 4 KiB pages are unmeasured; T1's bar of 35 GB/s is a hope. Budget the pull from T1, not from 45.
- The pull should read parts through the slot table's UAVs, so no part ever changes state between a pull and a store pass.
- The hand-back at a first declared write waits for the card to reach the previous prelude with the submission lock held: up to everything in the air. Count its ms in U0, not only its events.

### Objections I tried and that failed

1. **"Copies" on the frame line is not what the design removes.** The designer already says so, and the code agrees: the figure is the wall time of the refresh spans, asking included (Z/host.rs:14326-14342, 14629-14634), plus the steps (13449-13450); the sends are separate (Z/host/send.rs:442-457).
2. **Torn dwords.** The host maps the title's write-combined memory as plain cached memory (H/xmem.rs:98-101), so no store hides in a write-combining buffer from the card's read. I found no source for or against a torn aligned dword across PCIe, as the designer says. T3 is the right test. A mixed struct can only come from a title write that races its own in-flight list.
3. **A second queue or the prelude reorders something.** E adds no queue. The sync list is already its own `ExecuteCommandLists` call on the drawing queue, ahead of the plan's lists (Z/host.rs:9179, 9278), so buffer states decay between it and the lists, and a signal can follow it. Sends and pulls of one plan touch different pages.
4. **Binding in place is illegal in the states draws need.** Not illegal. Exa (https://learn.microsoft.com/en-us/windows/win32/api/d3d12/nf-d3d12-id3d12device3-openexistingheapfromaddress): a diagnostic heap in system memory; the file-mapping page says placed and reserved resources are allowed, limited by flags the app cannot choose. MEASURED (Z/inplace.rs:28-33): buffers need the cross-adapter flag; textures only row-major with one level. The design's 0 % rests on speed, and that reasoning stands.
5. **Section 4's rule reverts a newer store.** I walked the cases: a later pass (queue order forbids it); partial dwords (the pass under construction merges with the title's bytes and stores, `W\build-zerocopy-store` store.rs:55-62, so title and card differ only where the title wrote); a stale twin (the rule then copies title bytes, which equal the card's); undeclared shader writes beside a title write (kept, as under R3-1); a reset after a fence (R3-1e test 5 passes). None breaks it. What remains is P0-1, and that the pull now loads title memory on the card.
6. **Our own early writes.** Every plan before Q has been taken when Q is prepared, so the registry of unrun pulls is complete at that moment. Rule E-2 is enough, if section 6 item 10 holds.

### The one measurement that would most change the verdict

From U0, in the second console mode: **the MB a frame of copy-up bytes in never-written copies in the card's memory that lie on memory with a part open today, split by backing.** Near zero, U1 is dead as scoped and the work belongs to private memory or to U4. If it is large, the next number is the byte-level rewrite count against the delay in presents (P0-1).
