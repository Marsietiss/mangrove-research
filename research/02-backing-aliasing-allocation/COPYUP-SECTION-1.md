# COPYUP-SECTION-1: copying up section memory the write watch cannot answer for (Opus, 2026-12-01, documents only)

No code, build, run or post. Kit 10.0.26100.9661; rules by id from docs\contracts, own words.
Labels: MEASURED (our logs), DERIVED (arithmetic on MEASURED), CODE (read in build-wcnb unless said), KIT, EXA, THEIRS, GUESS.
Runs: 20261201-075341 (shop) and -075750 (heavy), exe aab59463c, copy-all, 256 lists. The count's own 10-12 ms is in them: shares and thread ms, never frame ms.

## 0. What the numbers say before any design (this changes the question)

| # | Finding | Label |
|---|---|---|
| F1 | **The 4 KiB compare the brief asks for (c) is already there.** Known guarded ranges of a landed card copy go through `take_landed_in` (shadow.rs 6632): title against the CPU side, 4 KiB at a time, only unlike pages staged and sent. The count fits that: 2,147-2,408 ranges x 4 KiB = 8.8-9.9 MB, plus the 1.2-1.4 MB whole-route `written` takes = the 10-11 MB staged. So of 21 MB read about 9-10 MB lie in pages that changed and about **12 MB in unchanged 4 KiB pages (55 %)**. "80 % unchanged" is dwords, not pages. Caveat: the count models every page as landing-noted; pages not noted are copied whole (so the true send can be higher) | CODE + DERIVED |
| F2 | **Reading is not the dear part.** Windows: 19-21 MB in 0.4 ms. Cause `unchanged`: 8.0-8.2 MB in 0.84-1.31 ms = 0.11-0.16 ms per MB (caches warmed by the count's own pre-read). The 12 MB of F1 cost 1.3-1.9 ms of helper time. That is the **ceiling of every "read less" idea**; the rest of the 4.4-6.3 ms is copying about 2,200 changed pages and noting them (about 1.4-2 us each) | DERIVED |
| F3 | **Guard machinery around that read: 7.5-8.7 ms thread a frame**: other views armed 2.6-2.9; aliased opens 1.1-1.3 + notes 0.4-0.5; guards' lock waits 2.2-2.7; waits for openings 1.06-1.09; settle 0.25-0.27. Not in it: kernel dispatch of the faults (GUESS 2-4 us each = 0.9-1.9 ms, title threads), arming of plain runs | MEASURED sum |
| F4 | Faults: 10,847-11,940 a second at about 25 fps = **430-475 a frame**, 217-232 aliased. Other views armed 235-264. The two are nearly equal: what is re-armed as "another view" is the view the title just wrote through (`open_one_view`). So at most 18-33 other-view armings a frame can be of views nobody wrote | MEASURED, DERIVED |
| F5 | F4 **nearly kills ZEROCOPY-IDEAS row 1** (copy-destination views read-only, never built): its 2.9-3.3 ms assumed 2 of 3 other-view armings are destinations; here it is at most 8-13 %, about 0.2-0.4 ms. One scene pair; the fault book (section 4) can confirm | DERIVED |
| F6 | S0's "9-12 distinct blocks, 172-205 re-arm events" is NOT a count of real guard events: it is a model by value on would-be-kept copies at the 1 MiB floor (wccount.rs REARM_*). It says that a block of that family is rewritten before about 17 of 18 submissions. Nobody has the concentration of the real 430-475 faults | CODE |
| F7 | Title threads wait 18 ms a frame at presents; the prepare thread works 38 ms. So time saved on title threads (dispatch, opening) buys little frame time; time saved in arming and reading (submit + refresh helpers) can | MEASURED + GUESS |

Consequence: the prize is not the 21 MB. It is (armings + lock + openings) plus up to 2 ms of reading, if the events sit in few blocks that are rewritten for nearly every submission. "Never guard those, but do not copy them whole either" is the shape.

**Ceilings (thread ms a frame, DERIVED):** read less at most 1.3-1.9; send less (dword instead of 4 KiB pages: 5.6-6.2 MB less) 0.06 ms/MB x 6 = 0.4 + about 0.5 ms of bus; guard machinery up to 8.7, of which the hot share.

## 1. Contract map (all ideas)

KIT question 1: the console has one memory per page at every address (MEM-A16, LD-A1), no fault and no wait in a store (WT-A1), and a submission reads every store made before the submit call (CP-A25). A later store need not be seen unless the title held the list (GX-A17). The kit is SILENT on host tracking, guards and handlers (WT-A26), on the backing a query shows (MEM-A33) and on the exact read moment (CP-A2).

| Rule | Duty here |
|---|---|
| CP-A25 | no design may lose a store made before submit, through any address, by CPU or kernel |
| MEM-A16, WT-A9 | a store through the 3rd (or 60th) address counts; the rule must not depend on which view faulted |
| LD-A1, LD-A16 and "same-value store after a card write" (B7) | a page whose card side may differ from title memory cannot be judged by value |
| WT-A20, WT-A22 | kernel and DirectStorage writers have no fault: they must be told or be seen by value |
| WT-A1, WT-A4 | not guarding is nearer the console than guarding (no fault; the query shows the title's own protection) |
| MEM-A14, WT-A14 | remap / unmap forgets everything kept about the page |
| WT-A26, MEM-A33 | SILENT: do not add title-visible changes |

## 2. The ideas, judged

Savings are thread ms a frame, DERIVED from section 0 unless marked.

| Idea | Sequence that makes it miss a write / why it dies | Rules | Saves | Verdict |
|---|---|---|---|---|
| **a1** second view, tracked differently | The page-table entry of a view carries protection and dirty state for THAT view only. A title store through its own address sets nothing on ours. Also the kernel's write watch is refused on a view (CODE, EXA: needs VirtualAlloc with the flag; EXA: placeholder + write-watch flag = error 87; THEIRS bench: 87 on views) | CP-A25 broken | 0 | DEAD |
| **a2** title view read-only, ours writable (store emulation) | Correct (fault -> store done through our view). Exists: `VICTORY_STORE_BESIDE`, `VICTORY_COPY_BESIDE` (titlewrite.rs, off). Any store form not decoded opens the block as today. Dear for fills (one fault a store), so it stops at 4 stores | kept; WT-A26 SILENT as today | see d2 | RIDER, section 5 |
| **a3** copy-on-write title view, ask which pages went private | Stores land in a private page: no other address shows them | MEM-A16 broken | - | DEAD (also in the old dead list) |
| **b1** 4 KiB guards on the hot blocks | Safe (unread = read-only). 2,150-2,400 changed pages a frame = 1,700-1,900 more faults x (2-4 + 5 us) = 12-17 ms for a 1.3-1.9 ms ceiling | kept | negative | DEAD by cost |
| **b2** 4 KiB guards + predicted opening (a fault opens the pages this block wrote the last N times; the rest stay read-only; re-arm and re-read only what was opened) | None found: a page outside the prediction faults by itself; an opened page is read. Kills if a page is re-armed after it is read (order: arm, then read) or if one of several views is left open | kept | at most 1.3-1.9 read, minus extra faults and up to 16 protection runs a block | NOT NOW: the prize is the small half |
| **b3** never guard hot blocks, tell them as written, copy whole | Safe, over-copies: judged (GUARD_REST=17000 worse; POMXARK T27/T50 47 -> 146 ms; "learned hot blocks" copies x10) | kept | negative | DEAD |
| **b4** batched re-arms | protect_runs A/B neutral (re-armed blocks are rarely adjacent, board 10:46) | kept | 0 | DEAD |
| **c1** hash vector per block | Must read all of T to hash it; saves only the read of the CPU side; a collision is a lost write | CP-A25 by probability only | < 1 | DEAD (compare is exact and costs the same T read) |
| **c2** dword compare on the guard route (send less) | Same-value store over a card byte: not sent | LD-A1 / B7 broken unless C == H | 0.4 + 0.5 bus | DEAD as SEND_GAP died; also up to 10x ranges |
| **d1** read only what the lists name | The 174 MiB buffer is one view in places; bindless / by-address reads are invisible; named ranges are already used | CP-A25 | unknown | DEAD until a buffer's whole-range readers are counted |
| **d2** writes announced by the title's memcpy / memset (import hook, exists: COPY_BESIDE) | A store not through the import still faults (block stays read-only): safe. Today it tells the whole block; it could tell 4 KiB parts | kept | old run faults-1: a third of the fault TIME was memcpy: up to a third of F3's fault side | RIDER, section 5 |
| **d3** fences / map calls as announcements | The ring is filled by plain stores; fences say when, not where | - | 0 | DEAD alone; "when" is used by b5 |
| **e** predictor, sample the rest | Any unguarded unsampled page: title stores there once, the sample comes N frames later: missed. With the rest guarded it is b2; with ALL open pages sampled every submission it is b5 | CP-A25 broken as stated | - | DEAD as stated |
| **b5 SAMPLED BLOCKS**: the hot blocks are left writable at all their addresses; once per submission that reads them they are compared (4 KiB, exact) against OUR mirror; copies read the MIRROR | Section 3: K1-K11, each answered | kept; better on WT-A1, A4, A20 | up to F3's hot share (bar: 70 % of it = about 5) + part of the read, minus the samples | **TAKE FURTHER (count)** |
| **f1** card compares title memory at execution | Reads live: later bytes, CPU side no longer what the card got (POMXARK-P3-1 P0-1, P0-2) | LD-A1 broken | 21 MB / 31.6 GB/s = 0.7 ms of card, CPU side still needed | DEAD |
| **f2** idle copy queue snapshots hot blocks right at prepare, into card AND PC memory | Read moment about 0.1 ms after submit. The CPU side must equal what the card got, so it comes back over the bus, and prepare waits a fence 18 times a frame | CP-A25 kept; "bytes as at submit" bent | about 0: 18 fence round trips >= 1.8 ms GUESS | NOT NOW |
| **g** write-combining alias | Says nothing about who wrote; one cache class per page | MEM-A17 | 0 | DEAD |
| **h1** ETW page-fault events | A store into a present writable page makes no fault, so no event; needs the system logger (administrator); delivery is buffered and can drop | CP-A25 broken | - | DEAD (EXA) |
| **h2** hypervisor dirty bitmap | User-mode API exists, but reports pages written by a GUEST processor: the title would have to run in a partition, without our D3D12 | - | - | DEAD (EXA) |
| **h3** protection keys, AMD/Intel write logging, sampling counters | Windows has no user call to tag a page with a key (EXA, earlier WCNB L5); page-modification logging and IBS need ring 0. Debug registers: 4 x 8 bytes. Cache-line monitors: one line | - | - | DEAD (driver not allowed) |
| **h4** PAGE_GUARD (kernel clears it itself: no opening call) | Fires on reads too, per 4 KiB, and kernel writes into it fail | WT-A20 risk, WT-A26 | - | DEAD |
| **i1** private write-watched backing (LOW_PRIVATE_WATCH) | Correct only with fall-back to views (our port). JUDGED: 3.74 ms asking; a resetting ask costs 30-70 us whatever its size. Confined to hot blocks: 18 asks x 10-40 separate 64 KiB allocations = 180-720 calls (2 us idle, 14 us busy) = 0.4-10 ms, plus one-copy-per-address fall-backs | MEM-A16 / A14 with fall-back; A33 SILENT | about 0 | DEAD for speed |
| **i2** swap a fresh page under the title's address at each take (no copy, frozen old page) | Remap windows (WT-A14), 3-60 addresses, a mapping call per event dearer than a protect | WT-A14 | negative | DEAD |
| **i3** rewrite the title's hot store sites | THEIRS: 1,000 faults a frame removed, frame unchanged; patches title code | WT-A26 | 0 (theirs) | DEAD |

## 3. b5, SAMPLED BLOCKS

### 3.1 Why it is not the judged failure
Judged variants left blocks open and copied them WHOLE at every asking of every copy. Here: (1) one sample per physical block per submission, shared by all copies and all addresses; (2) it names 4 KiB parts in the existing journal, so a copy takes only those; (3) the set is bounded and a block must EARN it; (4) samples replace a take that happens anyway.
**Break-even (DERIVED):** one event today = open about 5 us + arm about 11 us (2.58 ms / 235) + dispatch 2-4 (GUESS) + lock share + a 64 KiB read (7-10 us at F2's rate): about 27-30 us. One sample = 7-10 us. So a block pays when it is written before more than **about 1 in 3** of the submissions that read it. Enter at 60 %, leave under 30 %.
EXA: another emulator fork's commit describes the same policy (often-written pages left writable and copied at each collect, the rest guarded, armed before named, hot ones probed every 32 intervals). Idea only: its licence / quality rule (port, never merge) applies and nothing of it was read into this.

### 3.2 Mechanism
- **Mirror M**: one 64 KiB arena slot per sampled PHYSICAL page (section, offset), cap 64 slots (4 MiB). Only copies of title memory read it.
- **Promotion** happens at an asking that found the block written (so it is already open): instead of arming: all its addresses left or made writable, M := T, journal notes the block WHOLE at that asking (as today), the copies of that asking read M.
- **Sample**, inside `writes_with` / `ask_once` before the answer, under the range hold, plus a small lock per slot (aliases hold other ranges): for each 4 KiB part compare T with M (AVX2); unlike: copy T into M (each byte read once), note the part in the journal AFTER the copy, at a number taken before the compare. One sample per (slot, submission number): a second asker of the same submission uses it.
- **Take**: `copy_now` / `take_landed` of a sampled block read M, never T. Everyone who cannot read M is told WHOLE at every asking (the existing meaning of a resting block) and so blocks promotion of that block (3.3 K8).
- **Demotion**: arm every address read-only (today's path), THEN a last sample, then publish clean. Kernel-writer, remap, unmap, free: slot dropped first.
- Answers elsewhere: a sampled block is never clean, published, protected or resting-expired.

### 3.3 The sequences that would lose a write, and the answer
| # | Sequence | Answer | Test that must fail first |
|---|---|---|---|
| K1 ABA | sample sees v1; a copy then reads T after the title stored v2; title stores v1 back; next sample: unchanged: the copy keeps v2 for good | copies read M, not T | T1: take from T instead of M -> stale byte; with M -> equal |
| K2 same value over a card byte | card has c (not in title memory: kept / no-back copies, lazy-held), title stores the value T already holds | such blocks are not eligible: any holder in keep / unified_back / WC_NO_BACK / lazy state, or a declared writer whose landing has not been merged. Where a landing is merged, T == H == C again and a store of another value is seen | T2: kept copy + same-value store: must be lost if the exclusion is removed |
| K3 store during the sample | store after the compare of its part: next sample sees it; store while the part is copied: T and M may differ: next sample sees it. A store before the submit call is before the compare (the submit hand-over is a locked operation) | the number is taken before the compare, the note made after the copy | T3: 8 writers, 10^6 rounds, byte-exact reference; control: note before copy |
| K4 demotion race | a store between the last sample and the read-only protection | arm first, then sample, then publish | T4: skip the post-arm sample -> lost |
| K5 promotion race | store after M := T | block is open from then on; next sample sees it | in T3 |
| K6 aliases, 65+ addresses | store through a third address | by value, address-blind (better than today: MANY_VIEWS gap WT-A9 goes) | T5: 3 and 65 views; control: the guard path with 65 |
| K7 kernel / DirectStorage | no fault | by value; nothing armed, so the kernel write cannot fail (WT-A20 better) | T6: ReadFile and by-page-number write into a sampled block |
| K8 other consumers | textures told by the guard (GUARD_TELLS_TEXTURES=1), descriptor-heap mirror, small buffers (memory.rs 293/554) read T and rely on fault or clean bits | not eligible unless every consumer of the block is a buffer copy; a new consumer demotes first | T7: texture on a sampled block: must be told |
| K9 our own landing writes T | sample takes it for a title write: an extra take, echo-compared as today; never lost. The landing side: `written_since_taken` (not clean, not protected) answers "title wrote" for ever, and the paths that read it or the bits (host.rs 4732, merge rules) change behaviour | **open: the refuter must trace every reader of CLEAN / PROTECTED / BESIDE / stamps on the landing side.** Until then blocks with a landing in the last 64 frames are not eligible | T8: landing beside a title store in one dword, sampled vs guarded: same final bytes |
| K10 remap / free / split | M is of another page | `title_memory_*` drop the slot before the change; keyed by section + offset, checked at sample | T9 |
| K11 non-temporal stores | the title owes its barrier before submit (CP-A7) | kept | T3 with movnti + sfence |

### 3.4 Rules
Kept: CP-A25 (K1, K3, K4), MEM-A16 / WT-A9 (K6), WT-A20 / A22 (K7), LD-A1 / A16 only inside the eligibility (K2, K9). Better than today: WT-A1, WT-A4. SILENT: none new (it removes guards). Stricter than the kit: "title wins" kept.

### 3.5 What it can save (thread ms a frame)
With the hot set holding 70 % of events, 300-330 events: arming 1.8-2.0, openings + notes 1.1-1.2, opening waits 0.7, lock 0.8-1.2 (half of its share) = **4.4-5.1**, plus about 0-1 of reading, minus samples. Samples: D blocks x 18 submissions x 64 KiB x 0.11-0.16 ms/MB: D = 12: 1.6-2.3; **D = 24: 3.2-4.5; D = 48: 6.5-9**. (Today's read of the same blocks is inside the 4.4-6.3 and goes away, about 7-10 us an event.) So net = (4.4-5.1) + (about 2.2-3.3 read gone) - samples: about **+4 to +6 at D = 12, +2 to +5 at D = 24, about 0 or worse at D = 48**. On preparation-side threads only (arming + read - samples, openings excluded): about +2 at D = 12, +0 to +2 at D = 24. Frame: **0-1 ms (GUESS)**.
D is the whole question, and nobody has measured it.

### 3.6 Strongest reason against
1. **Fewer faults have not moved frames for anybody.** THEIRS: 1,000 faults a frame removed, no change; protection time 19.0 -> 2.25 ms a frame, no frame gain (tikD1337). Our title threads already wait 18 ms at presents (F7).
2. **The hot blocks may be exactly the ineligible ones.** S0: in would-be-kept copies 3.7 of 5.6 MB re-sent are same-value title stores over card memory, and the hot blocks lie in the 174 MiB heap that the card writes as well (mixed pages 383 in 33 blocks). K2 and K9 then exclude them, and in the modes the user plays (copy-back reduced) more so. b5 is built for pages only the title writes; those may be the cold ones.
3. Samples grow with D x submissions; a flat distribution kills it outright.

## 4. Count stage (the only thing proposed)

**C0, no new code, first:** `VICTORY_FAULT_BOOK=<file>` (faultbook.rs; diagnostics builds only: the copyup exe is NOT one, its strings have no such name) records 40 frames of every fault, block, instruction, thread, lock wait, taking, asking. Ride any diagnostics run at both spots. It answers: concentration (top 8 / 16 / 24 / 48 blocks' share of faults), events per block per asking, share of instructions inside the runtime's memcpy (d2), which address faults (F5). Offline script, no change in the game. Limits: armings of other views made outside the lock (`alias_note`) are not recorded; the book takes a lock per record, so order and counts only, no times. **Stop here if the top 24 blocks hold under 60 % of the faults at either spot.**

**C1, `VICTORY_SECTION_COUNT=1`** (launch-only, default off; off = one cached load per site, no allocation; unit test). Nothing is protected, opened, taken or sent differently.
| Counter | Where | What |
|---|---|---|
| fault ring | `on_write` after an opening | block, ns, instruction class (memcpy / other), aliased; fixed ring, no lock, no allocation; overflow counted |
| arm | `Arming::finish`, `protect_here`, `protect_alias` | block, other views, ns, thread kind (submit / refresh helper) |
| consumers | buffer copies, texture.rs 1402 / 1432, descriptor mirror, memory.rs 293 / 554 | bytes and takes per block per submission, by consumer |
| model set | drained at frame end; addresses folded to section + offset | per physical block: events per reading submission f; members at f >= 0.6 (leave < 0.3), cap 64, transitions a frame |
| model sampler | first asking of a submission that covers a member, under the hold | T against a counting mirror: ns, parts unlike, bytes; split by the thread that did it |
| eligibility | same moment | bytes / events excluded by K2 (kept / unified / lazy / unmerged writer), K8 (consumer), K9 (landing < 64 frames) |
| ABA | after a real take of a member | bytes where the CPU side just taken differs from the counting mirror (K1 made live) |
| misses | member the guards call clean at an asking | bytes where T differs from the mirror, split into "our landing" and "nobody told" |
| critical path | per refresh fan-out | guard arming + read ns of the job that ended last |
The counting mirror must be refreshed by the model sampler only. Own cost printed (expected 13-36 MiB read a frame, 2-6 ms): shares only; the run's frame ms is not a baseline.

**Controls that must fire (a zero without them proves nothing), a test thread with two own section pages, never the title's:**
1. store v2, let a take read it, store v1 back between two samples: ABA counter > 0.
2. store through a third mapping: sampler sees it (> 0); run the same with the sampler pinned to one address's fault bits: 0.
3. a write by ReadFile with the told hook skipped: "nobody told" > 0.
4. a kept-copy page with a same-value store: must land in the K2 exclusion, and a build with that exclusion off must show it unseen by value.
5. a member block with one changed byte the sampler is told to skip: misses > 0.
6. 1 ms spin inside the sampler: the cost bar must fail.

**Bars, both spots, 20 s medians, all must hold; fixed now, no second tuning:**
- B1 at most 24 members hold >= 60 % of all real faults + armings.
- B2 eligible share of members' events >= 60 %, in copy-all; printed as well for the mode users play (release defaults). If under 30 % there: b5 is not worth building whatever copy-all says.
- B3 modelled net >= 3.0 ms thread, of which >= 1.5 ms on submit + refresh-helper threads, with eligible events only and the MEASURED sample ns.
- B4 critical path: the arming + read time of the last-finishing job sums to >= 1.0 ms a frame (else no frame gain is possible).
- B5 "nobody told" = 0; transitions <= 20 a frame; ring overflow = 0.
Kill: any bar missed = b5 stops; a miss on B4 alone also closes "read less" on guards (b2).
**Cost to build:** C0 an offline script (about 80 lines). C1 about 400-500 lines, one commit, one Sonnet agent + independent review. b5 itself about 900-1,200 lines in watch.rs / shadow.rs plus T1-T9: only after a passed count and a refute.

## 5. Second pick, cheaper and already in the tree: COPY_BESIDE / STORE_BESIDE
Both exist in our tree, off, never judged (MAX-LEONIDA-1 #3; no board verdict). A memcpy / memset of the title through the import, or a decoded faulting store, is done through our own view; the block stays read-only, so neither it nor the next taking changes a protection (a2, d2). THEIRS (4060 Ti, STORE_BESIDE): -0.56 to -2.36 ms standing, -1.7 +- 0.7 walking; their follow-up saw fewer faults and no change. Safe by construction (what is not understood faults as today); the told bit is per block, so the 64 KiB read stays.
- Arithmetic: at most the memcpy share (a third of fault time in an old run) of openings, armings and dispatch = about 1.5-2 ms thread, unknown part on the prepare side.
- Before any run: read titlewrite.rs against K9 (stores that land while our landing merges), atomics, WT-A14 remap (`put_beside` uses `title_memory_reading_now`), and that `DONE` is printed in the exe used. C0's instruction classes say the share first. Then one live-free paired launch A/B stacked on another run.
- Must fail first: a store of a form the decoder does not know must still be made and told (block opens).
- Reason against: hot fills store many times a block, so they reach the 4-store limit and open as today; the gain is for sparse stores.

## 6. Not worth more time
Section windows (19-21 MB, 0.4 ms); sends (0.4 ms + 0.5 ms bus); (a1), (a3), (b1), (b3), (b4), (c1), (c2), (e), (f1), (g), (h1-h4), (i1-i3). Row 1 of ZEROCOPY-IDEAS: re-check on C0's book before building (F5).

## 7. What each source gave; not checked
- **Code graph** (src-ondemand): callers of `writes_with` (`writes`, `take_with`, `arm_for_textures`), `put_beside` (store, in_pieces), neighbours of `guard` (guard_run, cover_armed), `take_landed_in`; its line numbers differ from build-wcnb, so all were confirmed in the tree. It did not show the dstorage / files callers of `kernel_writing` (grep).
- **Kit graph:** only the page nodes of the write-watch and physical-mapping calls; nothing on a host tracking its own sections. The rules came from docs\contracts.
- **Notes graph:** one useful hit: the protect_runs A/B (neutral). History came from grep (ZEROCOPY-IDEAS, MAX-ALIASFAULT-1, MAX-GDKX-TRACKING-1, MAX-LEONIDA-1, MAX-LOWPRIVATE-1, ZEROCOPY-POMXARK, WORKBOARD).
- **Exa:** write watch only on VirtualAlloc memory with its flag; placeholder reservation with that flag refused (87); the working-set private flag shows copy-on-write; ETW fault types need the system logger; hypervisor dirty bitmap is for guest memory; fork bench: fault 2-2.5 us, re-arm 3 us, protect 1.3 us at 4 KiB (Wine, not ours); a GC paper: user fault callback 7,000 cycles (2010s laptop).
- **Not checked:** D; which thread arms how much; whether `take_landed`'s notes or its compare dominate the 4.4-6.3 ms; every landing-side reader of the guard bits (K9); the true share of hot blocks with a texture or descriptor consumer; unmeasured on other cards. Nothing was run.
